using System.Globalization;
using System.Text.Json;
using Microsoft.CodeAnalysis;
using Microsoft.CodeAnalysis.Completion;
using Microsoft.CodeAnalysis.Diagnostics;
using Microsoft.CodeAnalysis.FindSymbols;
using Microsoft.CodeAnalysis.Formatting;
using Microsoft.CodeAnalysis.MSBuild;
using Microsoft.CodeAnalysis.Text;

namespace VisualCodeSharp.RoslynBridge;

public sealed record DiagnosticDto(
    int Line,
    int Col,
    int EndLine,
    int EndCol,
    string Severity,
    string Message,
    string? Code);

public sealed record CompletionDto(
    string Label,
    string InsertText,
    string? Detail,
    string? SortText,
    string? FilterText,
    string? Kind);

public sealed record LocationDto(
    string Path,
    int Line,
    int Col,
    int EndLine,
    int EndCol);

public sealed record DefinitionDto(
    LocationDto[] Locations,
    string? Symbol,
    bool Metadata,
    string? Reason);

public sealed record FormatDto(
    bool Ok,
    bool Changed,
    string? Text,
    string? Reason);

/// <summary>
/// Owns the Roslyn workspace. All requests are serialized through a semaphore
/// so the mutable Solution snapshot is only touched by one request at a time.
/// </summary>
public sealed class BridgeService
{
    private const int MaxCompletionItems = 300;

    private readonly Action<string, object> _notify;
    private readonly SemaphoreSlim _gate = new(1, 1);

    private MSBuildWorkspace? _workspace;
    private Solution? _solution;
    private string? _root;

    public BridgeService(Action<string, object> notify) => _notify = notify;

    private static void Log(string message) => Console.Error.WriteLine($"[bridge] {message}");

    public async Task<object?> HandleRequestAsync(string method, JsonElement p)
    {
        await _gate.WaitAsync();
        try
        {
            return method switch
            {
                "initialize" => new
                {
                    name = "VisualCodeSharp RoslynBridge",
                    version = "0.1.0",
                },
                "workspace/open" => await OpenAsync(GetString(p, "path")),
                "textDocument/didOpen" or "textDocument/didChange" => await UpdateDocumentAsync(
                    GetString(p, "path"),
                    GetString(p, "text")),
                "textDocument/didClose" => new { ok = true },
                "textDocument/completion" => await CompleteAsync(
                    GetString(p, "path"),
                    GetInt(p, "line"),
                    GetInt(p, "character")),
                "textDocument/definition" => await DefinitionAsync(
                    GetString(p, "path"),
                    GetInt(p, "line"),
                    GetInt(p, "character")),
                "textDocument/formatting" => await FormatDocumentAsync(GetString(p, "path")),
                "shutdown" => new { ok = true },
                _ => throw new InvalidOperationException($"Unknown method '{method}'."),
            };
        }
        finally
        {
            _gate.Release();
        }
    }

    public async Task HandleNotificationAsync(string method, JsonElement p)
    {
        await _gate.WaitAsync();
        try
        {
            switch (method)
            {
                case "textDocument/didOpen":
                case "textDocument/didChange":
                    await UpdateDocumentAsync(GetString(p, "path"), GetString(p, "text"));
                    break;
                case "exit":
                    Environment.Exit(0);
                    break;
                default:
                    Log($"Unhandled notification '{method}'.");
                    break;
            }
        }
        finally
        {
            _gate.Release();
        }
    }

    // ------------------------------------------------------------------ workspace

    private async Task<object> OpenAsync(string rawPath)
    {
        var path = Path.GetFullPath(rawPath);
        Log($"Opening workspace '{path}'.");

        _solution = null;
        _workspace?.Dispose();
        _workspace = null;

        string? solutionPath = null;
        string? projectPath = null;

        if (Directory.Exists(path))
        {
            _root = path;
            solutionPath = FindFirstFile(path, "*.sln") ?? FindFirstFile(path, "*.slnx");
            if (solutionPath is null)
            {
                projectPath = FindProjectRecursive(path, maxDepth: 4);
            }
        }
        else if (IsExtension(path, ".sln") || IsExtension(path, ".slnx"))
        {
            solutionPath = path;
            _root = Path.GetDirectoryName(path);
        }
        else if (IsExtension(path, ".csproj"))
        {
            projectPath = path;
            _root = Path.GetDirectoryName(path);
        }
        else
        {
            throw new InvalidOperationException(
                $"'{path}' is not a folder, solution or C# project. Open a folder that contains one.");
        }

        if (solutionPath is null && projectPath is null)
        {
            return new
            {
                ok = true,
                root = _root,
                solutionPath = (string?)null,
                projects = Array.Empty<string>(),
                message = "No solution or project found in the folder.",
            };
        }

        _workspace = MSBuildWorkspace.Create();
        _workspace.RegisterWorkspaceFailedHandler(e =>
        {
            var kind = e.Diagnostic.Kind.ToString();
            Log($"workspace {kind}: {e.Diagnostic.Message}");
            _notify("window/logMessage", new { level = kind, message = e.Diagnostic.Message });
        });

        if (solutionPath is not null)
        {
            _solution = await _workspace.OpenSolutionAsync(solutionPath);
            _root ??= Path.GetDirectoryName(solutionPath);
        }
        else
        {
            var project = await _workspace.OpenProjectAsync(projectPath!);
            _solution = project.Solution;
        }

        var projects = _solution.Projects.Select(pr => pr.Name).ToArray();
        Log($"Loaded {projects.Length} project(s): {string.Join(", ", projects)}");

        return new
        {
            ok = true,
            root = _root,
            solutionPath = solutionPath ?? _solution.FilePath,
            projects,
            documentCount = _solution.Projects.Sum(pr => pr.Documents.Count(D => D.FilePath is not null)),
        };
    }

    private static string? FindFirstFile(string dir, string pattern)
    {
        try
        {
            return Directory.EnumerateFiles(dir, pattern, SearchOption.TopDirectoryOnly)
                .OrderBy(f => f, StringComparer.OrdinalIgnoreCase)
                .FirstOrDefault();
        }
        catch (Exception ex)
        {
            Log($"Cannot scan '{dir}': {ex.Message}");
            return null;
        }
    }

    private static string? FindProjectRecursive(string dir, int maxDepth)
    {
        try
        {
            var options = new EnumerationOptions
            {
                RecurseSubdirectories = true,
                MaxRecursionDepth = maxDepth,
                IgnoreInaccessible = true,
            };
            return Directory.EnumerateFiles(dir, "*.csproj", options)
                .Where(f => !IsInBuildOutput(f))
                .OrderBy(f => f.Length)
                .FirstOrDefault();
        }
        catch (Exception ex)
        {
            Log($"Cannot scan '{dir}' for projects: {ex.Message}");
            return null;
        }
    }

    private static bool IsInBuildOutput(string file)
    {
        var parts = file.Split(Path.DirectorySeparatorChar, Path.AltDirectorySeparatorChar);
        return parts.Any(p => p.Equals("bin", StringComparison.OrdinalIgnoreCase)
            || p.Equals("obj", StringComparison.OrdinalIgnoreCase)
            || p.Equals("node_modules", StringComparison.OrdinalIgnoreCase)
            || p.Equals(".git", StringComparison.OrdinalIgnoreCase));
    }

    private static bool IsExtension(string path, string ext) =>
        path.EndsWith(ext, StringComparison.OrdinalIgnoreCase);

    // ------------------------------------------------------------------ documents

    private Document? FindDocument(string path)
    {
        if (_solution is null || string.IsNullOrEmpty(path))
        {
            return null;
        }

        var full = Path.GetFullPath(path);
        foreach (var project in _solution.Projects)
        {
            foreach (var document in project.Documents)
            {
                if (document.FilePath is not null &&
                    string.Equals(Path.GetFullPath(document.FilePath), full, StringComparison.OrdinalIgnoreCase))
                {
                    return document;
                }
            }
        }

        return null;
    }

    private async Task<object> UpdateDocumentAsync(string path, string text)
    {
        var full = Path.GetFullPath(path);
        var document = FindDocument(full);
        if (document is null || _solution is null)
        {
            PublishDiagnostics(full, Array.Empty<DiagnosticDto>());
            return new { ok = false, reason = "notInWorkspace" };
        }

        var solution = _solution.WithDocumentText(document.Id, SourceText.From(text), PreservationMode.PreserveValue);
        _solution = solution;
        var updated = solution.GetDocument(document.Id)!;

        try
        {
            // SemanticModel.GetDiagnostics covers syntax + semantic diagnostics for this
            // document's syntax tree without running the full solution analyzers.
            var model = await updated.GetSemanticModelAsync();
            if (model is not null)
            {
                var diagnostics = model.GetDiagnostics();
                var forFile = diagnostics
                    .Where(d => d.Location.IsInSource && PathsEqual(d.Location.GetLineSpan().Path, full))
                    .Select(ToDto)
                    .ToArray();
                PublishDiagnostics(full, forFile);
            }
        }
        catch (Exception ex)
        {
            Log($"Diagnostics failed for '{full}': {ex.Message}");
        }

        return new { ok = true };
    }

    private static bool PathsEqual(string? a, string b)
    {
        if (string.IsNullOrEmpty(a))
        {
            return false;
        }

        try
        {
            return string.Equals(Path.GetFullPath(a), b, StringComparison.OrdinalIgnoreCase);
        }
        catch
        {
            return false;
        }
    }

    private void PublishDiagnostics(string path, IReadOnlyList<DiagnosticDto> diagnostics) =>
        _notify("textDocument/publishDiagnostics", new { path, diagnostics });

    private static DiagnosticDto ToDto(Diagnostic d)
    {
        var span = d.Location.GetLineSpan();
        var severity = d.Severity switch
        {
            DiagnosticSeverity.Error => "error",
            DiagnosticSeverity.Warning => "warning",
            DiagnosticSeverity.Info => "info",
            _ => "hidden",
        };
        return new DiagnosticDto(
            span.StartLinePosition.Line,
            span.StartLinePosition.Character,
            span.EndLinePosition.Line,
            span.EndLinePosition.Character,
            severity,
            d.GetMessage(CultureInfo.InvariantCulture),
            d.Id);
    }

    // ------------------------------------------------------------------ completion

    private async Task<object> CompleteAsync(string path, int line, int character)
    {
        var document = FindDocument(path);
        if (document is null)
        {
            return new { items = Array.Empty<CompletionDto>(), reason = "notInWorkspace" };
        }

        var text = await document.GetTextAsync();
        if (text.Lines.Count == 0)
        {
            return new { items = Array.Empty<CompletionDto>() };
        }

        line = Math.Clamp(line, 0, text.Lines.Count - 1);
        var textLine = text.Lines[line];
        var position = textLine.Start + Math.Clamp(character, 0, textLine.Span.Length);

        var service = CompletionService.GetService(document);
        if (service is null)
        {
            return new { items = Array.Empty<CompletionDto>(), reason = "noCompletionService" };
        }

        var completions = await service.GetCompletionsAsync(document, position);
        if (completions is null)
        {
            return new { items = Array.Empty<CompletionDto>() };
        }

        var items = new List<CompletionDto>();
        foreach (var item in completions.ItemsList.Take(MaxCompletionItems))
        {
            var insertText = item.DisplayText;
            try
            {
                var change = await service.GetChangeAsync(document, item);
                if (change.TextChange.NewText is { } newText)
                {
                    insertText = newText;
                }
            }
            catch (Exception ex)
            {
                Log($"GetChangeAsync failed for '{item.DisplayText}': {ex.Message}");
            }

            items.Add(new CompletionDto(
                item.DisplayText,
                insertText,
                item.InlineDescription,
                item.SortText,
                item.FilterText,
                item.Tags.FirstOrDefault()));
        }

        return new { items };
    }

    // ------------------------------------------------------------------ definition

    private async Task<object> DefinitionAsync(string path, int line, int character)
    {
        try
        {
            var document = FindDocument(path);
            if (document is null)
            {
                return new DefinitionDto(Array.Empty<LocationDto>(), null, false, "notInWorkspace");
            }

            var text = await document.GetTextAsync();
            if (text.Lines.Count == 0)
            {
                return new DefinitionDto(Array.Empty<LocationDto>(), null, false, "noSymbol");
            }

            line = Math.Clamp(line, 0, text.Lines.Count - 1);
            var textLine = text.Lines[line];
            var position = textLine.Start + Math.Clamp(character, 0, textLine.Span.Length);

            var model = await document.GetSemanticModelAsync();
            if (model is null || _workspace is null || _solution is null)
            {
                return new DefinitionDto(Array.Empty<LocationDto>(), null, false, "noSymbol");
            }

            var symbol = await SymbolFinder.FindSymbolAtPositionAsync(
                model,
                position,
                _workspace,
                CancellationToken.None);
            if (symbol is IAliasSymbol alias)
            {
                symbol = alias.Target;
            }
            if (symbol is null)
            {
                return new DefinitionDto(Array.Empty<LocationDto>(), null, false, "noSymbol");
            }

            var display = symbol.ToDisplayString(SymbolDisplayFormat.CSharpErrorMessageFormat);
            var sourceSymbol = await ResolveSourceSymbolAsync(symbol);
            if (sourceSymbol is not null)
            {
                var locations = CollectLocations(sourceSymbol);
                if (locations.Length == 0 &&
                    sourceSymbol is IMethodSymbol { MethodKind: MethodKind.Constructor } constructor &&
                    constructor.ContainingType is { } containingType)
                {
                    // Implicit constructors have no declaration location of their own.
                    var sourceType = await ResolveSourceSymbolAsync(containingType) ?? containingType;
                    locations = CollectLocations(sourceType);
                }
                if (locations.Length > 0)
                {
                    return new DefinitionDto(locations, display, false, null);
                }
            }

            if (symbol.Locations.Any(l => l.IsInMetadata) ||
                !symbol.Locations.Any(l => l.IsInSource))
            {
                return new DefinitionDto(Array.Empty<LocationDto>(), display, true, "metadata");
            }

            return new DefinitionDto(Array.Empty<LocationDto>(), display, false, "noSymbol");
        }
        catch (Exception ex)
        {
            Log($"definition failed for '{path}': {ex}");
            return new DefinitionDto(
                Array.Empty<LocationDto>(),
                null,
                false,
                $"error: {ex.Message}");
        }
    }

    private async Task<ISymbol?> ResolveSourceSymbolAsync(ISymbol symbol)
    {
        if (_solution is null)
        {
            return null;
        }
        try
        {
            var source = await SymbolFinder.FindSourceDefinitionAsync(
                symbol,
                _solution,
                CancellationToken.None);
            if (source is not null)
            {
                return source;
            }
        }
        catch (Exception ex)
        {
            Log($"FindSourceDefinitionAsync failed for '{symbol}': {ex.Message}");
        }
        return symbol.Locations.Any(l => l.IsInSource) ? symbol : null;
    }

    private static LocationDto[] CollectLocations(ISymbol symbol)
    {
        var seen = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
        var locations = new List<LocationDto>();
        foreach (var location in symbol.Locations)
        {
            if (!location.IsInSource)
            {
                continue;
            }
            var span = location.GetLineSpan();
            var file = span.Path;
            if (string.IsNullOrEmpty(file))
            {
                continue;
            }
            string full;
            try
            {
                full = Path.GetFullPath(file);
            }
            catch
            {
                full = file;
            }
            var key = $"{full}:{span.StartLinePosition.Line}:{span.StartLinePosition.Character}";
            if (!seen.Add(key))
            {
                continue;
            }
            locations.Add(new LocationDto(
                full,
                span.StartLinePosition.Line,
                span.StartLinePosition.Character,
                span.EndLinePosition.Line,
                span.EndLinePosition.Character));
        }
        return locations.ToArray();
    }

    // ------------------------------------------------------------------ formatting

    private async Task<object> FormatDocumentAsync(string path)
    {
        try
        {
            var document = FindDocument(path);
            if (document is null)
            {
                return new FormatDto(false, false, null, "notInWorkspace");
            }

            var original = await document.GetTextAsync();
            var formatted = await Formatter.FormatAsync(
                document,
                options: null,
                cancellationToken: CancellationToken.None);
            var formattedText = await formatted.GetTextAsync();
            var text = formattedText.ToString();
            var changed = !string.Equals(original.ToString(), text, StringComparison.Ordinal);
            return new FormatDto(true, changed, text, null);
        }
        catch (Exception ex)
        {
            Log($"formatting failed for '{path}': {ex}");
            return new FormatDto(false, false, null, ex.Message);
        }
    }

    // ------------------------------------------------------------------ json helpers

    private static string GetString(JsonElement p, string name) =>
        p.ValueKind == JsonValueKind.Object && p.TryGetProperty(name, out var v) && v.ValueKind == JsonValueKind.String
            ? v.GetString() ?? string.Empty
            : string.Empty;

    private static int GetInt(JsonElement p, string name) =>
        p.ValueKind == JsonValueKind.Object && p.TryGetProperty(name, out var v) && v.ValueKind == JsonValueKind.Number
            ? v.GetInt32()
            : 0;
}
