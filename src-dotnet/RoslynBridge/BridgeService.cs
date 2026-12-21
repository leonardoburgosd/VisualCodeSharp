using System.Globalization;
using System.Text.Json;
using Microsoft.CodeAnalysis;
using Microsoft.CodeAnalysis.CSharp;
using Microsoft.CodeAnalysis.CSharp.Syntax;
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

public sealed record CodeLensDto(
    string Symbol,
    string Kind,
    int References,
    int Line,
    int Col,
    int EndLine,
    int EndCol,
    int DeclarationLine);

public sealed record CodeLensResultDto(
    CodeLensDto[] Lenses,
    string? Reason);

public sealed record ReferenceItemDto(
    int Line,
    int Col,
    int EndLine,
    int EndCol,
    string LineText);

public sealed record ReferenceGroupDto(
    string Path,
    string RelativePath,
    ReferenceItemDto[] References);

public sealed record ReferencesResultDto(
    string? Symbol,
    string? Kind,
    int Total,
    LocationDto? Declaration,
    ReferenceGroupDto[] Groups,
    bool Truncated,
    string? Reason);

/// <summary>
/// Owns the Roslyn workspace. All requests are serialized through a semaphore
/// so the mutable Solution snapshot is only touched by one request at a time.
/// </summary>
public sealed class BridgeService
{
    private const int MaxCompletionItems = 300;
    private const int MaxCodeLenses = 200;
    private const int MaxReferences = 500;

    private readonly Action<string, object> _notify;
    private readonly SemaphoreSlim _gate = new(1, 1);

    private MSBuildWorkspace? _workspace;
    private Solution? _solution;
    private string? _root;

    public BridgeService(Action<string, object> notify) => _notify = notify;

    private static void Log(string message) => Console.Error.WriteLine($"[bridge] {message}");

    public async Task<object?> HandleRequestAsync(string method, JsonElement p)
    {
        if (method is "textDocument/codeLens" or "textDocument/references")
        {
            // Take an immutable snapshot and release the gate so long searches do
            // not block completion or definition requests.
            Solution? snapshot;
            string? root;
            await _gate.WaitAsync();
            try
            {
                snapshot = _solution;
                root = _root;
            }
            finally
            {
                _gate.Release();
            }

            if (method == "textDocument/codeLens")
            {
                return await CodeLensAsync(snapshot, GetString(p, "path"));
            }
            return await ReferencesAsync(
                snapshot,
                root,
                GetString(p, "path"),
                GetInt(p, "line"),
                GetInt(p, "character"));
        }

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

    private Document? FindDocument(string path) => FindDocument(_solution, path);

    private static Document? FindDocument(Solution? solution, string path)
    {
        if (solution is null || string.IsNullOrEmpty(path))
        {
            return null;
        }

        string full;
        try
        {
            full = Path.GetFullPath(path);
        }
        catch
        {
            return null;
        }
        foreach (var project in solution.Projects)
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

    // ------------------------------------------------------------------ code lens & references

    private static string KindOf(ISymbol symbol) => symbol switch
    {
        INamedTypeSymbol type => type.TypeKind switch
        {
            TypeKind.Class when type.IsRecord => "record",
            TypeKind.Struct when type.IsRecord => "record",
            TypeKind.Class => "class",
            TypeKind.Struct => "struct",
            TypeKind.Interface => "interface",
            TypeKind.Enum => "enum",
            TypeKind.Delegate => "delegate",
            _ => "type",
        },
        IMethodSymbol method => method.MethodKind is MethodKind.Constructor or MethodKind.StaticConstructor
            ? "constructor"
            : "method",
        IPropertySymbol => "property",
        IEventSymbol => "event",
        IFieldSymbol field => field.ContainingType?.TypeKind == TypeKind.Enum ? "enumMember" : "field",
        _ => "symbol",
    };

    private static string SafeFullPath(string? path)
    {
        if (string.IsNullOrEmpty(path))
        {
            return string.Empty;
        }
        try
        {
            return Path.GetFullPath(path);
        }
        catch
        {
            return path;
        }
    }

    private static string RelativePathOf(string? root, string fullPath)
    {
        if (!string.IsNullOrEmpty(root))
        {
            try
            {
                var relative = Path.GetRelativePath(root, fullPath);
                if (!relative.StartsWith("..", StringComparison.Ordinal))
                {
                    return relative.Replace('/', '\\');
                }
            }
            catch
            {
                // Fall through to the file name.
            }
        }
        return Path.GetFileName(fullPath);
    }

    private static HashSet<(string Path, int Start, int End)> DeclarationSpans(ISymbol symbol)
    {
        var spans = new HashSet<(string, int, int)>();
        foreach (var location in symbol.Locations)
        {
            if (!location.IsInSource)
            {
                continue;
            }
            var tree = location.SourceTree;
            if (tree is null || string.IsNullOrEmpty(tree.FilePath))
            {
                continue;
            }
            spans.Add((SafeFullPath(tree.FilePath), location.SourceSpan.Start, location.SourceSpan.End));
        }
        return spans;
    }

    private static async Task<int> CountReferencesAsync(ISymbol symbol, Solution solution)
    {
        var declarations = DeclarationSpans(symbol);
        var count = 0;
        try
        {
            var referenced = await SymbolFinder.FindReferencesAsync(symbol, solution, CancellationToken.None);
            foreach (var group in referenced)
            {
                foreach (var reference in group.Locations)
                {
                    if (reference.IsImplicit || !reference.Location.IsInSource)
                    {
                        continue;
                    }
                    var tree = reference.Location.SourceTree;
                    if (tree is null || string.IsNullOrEmpty(tree.FilePath) || !IsExtension(tree.FilePath, ".cs"))
                    {
                        continue;
                    }
                    var full = SafeFullPath(tree.FilePath);
                    if (declarations.Contains((full, reference.Location.SourceSpan.Start, reference.Location.SourceSpan.End)))
                    {
                        continue;
                    }
                    count++;
                }
            }
        }
        catch (Exception ex)
        {
            Log($"FindReferencesAsync failed for '{symbol.Name}': {ex.Message}");
        }
        return count;
    }

    private async Task<object> CodeLensAsync(Solution? solution, string path)
    {
        if (solution is null || !solution.Projects.Any())
        {
            return new CodeLensResultDto(Array.Empty<CodeLensDto>(), "noSolution");
        }
        if (string.IsNullOrWhiteSpace(path) || !IsExtension(path, ".cs"))
        {
            return new CodeLensResultDto(Array.Empty<CodeLensDto>(), "unsupportedLanguage");
        }
        var document = FindDocument(solution, path);
        if (document is null)
        {
            return new CodeLensResultDto(Array.Empty<CodeLensDto>(), "notInWorkspace");
        }

        try
        {
            var root = await document.GetSyntaxRootAsync();
            var model = await document.GetSemanticModelAsync();
            if (root is null || model is null)
            {
                return new CodeLensResultDto(Array.Empty<CodeLensDto>(), "unsupportedLanguage");
            }

            var fullPath = SafeFullPath(path);
            var seen = new HashSet<ISymbol>(SymbolEqualityComparer.Default);
            var candidates = new List<(ISymbol Symbol, SyntaxToken Token)>();
            foreach (var node in root.DescendantNodes())
            {
                SyntaxToken? token = node switch
                {
                    BaseTypeDeclarationSyntax type => type.Identifier,
                    DelegateDeclarationSyntax del => del.Identifier,
                    MethodDeclarationSyntax method => method.Identifier,
                    ConstructorDeclarationSyntax ctor => ctor.Identifier,
                    PropertyDeclarationSyntax property => property.Identifier,
                    EventDeclarationSyntax evt => evt.Identifier,
                    EnumMemberDeclarationSyntax member => member.Identifier,
                    VariableDeclaratorSyntax variable when variable.Parent is VariableDeclarationSyntax declaration
                        && declaration.Parent is FieldDeclarationSyntax or EventFieldDeclarationSyntax => variable.Identifier,
                    _ => null,
                };
                if (token is null || token.Value.IsKind(SyntaxKind.None))
                {
                    continue;
                }
                var symbol = model.GetDeclaredSymbol(node);
                if (symbol is null || symbol.IsImplicitlyDeclared)
                {
                    continue;
                }
                if (symbol is not INamedTypeSymbol
                    and not IMethodSymbol
                    and not IPropertySymbol
                    and not IFieldSymbol
                    and not IEventSymbol)
                {
                    continue;
                }
                // Partial declarations produce one lens, at their first source declaration.
                var firstSource = symbol.Locations.FirstOrDefault(l => l.IsInSource);
                if (firstSource is not null &&
                    !string.Equals(SafeFullPath(firstSource.SourceTree?.FilePath), fullPath, StringComparison.OrdinalIgnoreCase))
                {
                    continue;
                }
                if (!seen.Add(symbol))
                {
                    continue;
                }
                candidates.Add((symbol, token.Value));
            }

            var ordered = candidates
                .Select(c =>
                {
                    var span = c.Token.GetLocation().GetLineSpan();
                    return (c.Symbol, c.Token, Span: span);
                })
                .OrderBy(c => c.Span.StartLinePosition.Line)
                .ThenBy(c => c.Span.StartLinePosition.Character)
                .ToList();

            var lenses = new List<CodeLensDto>();
            foreach (var candidate in ordered)
            {
                if (lenses.Count >= MaxCodeLenses)
                {
                    Log($"codeLens truncated for '{fullPath}' at {MaxCodeLenses} declarations.");
                    break;
                }
                var references = await CountReferencesAsync(candidate.Symbol, solution);
                var span = candidate.Span;
                lenses.Add(new CodeLensDto(
                    candidate.Symbol.Name,
                    KindOf(candidate.Symbol),
                    references,
                    span.StartLinePosition.Line,
                    span.StartLinePosition.Character,
                    span.EndLinePosition.Line,
                    span.EndLinePosition.Character,
                    span.StartLinePosition.Line));
            }
            return new CodeLensResultDto(lenses.ToArray(), null);
        }
        catch (Exception ex)
        {
            Log($"codeLens failed for '{path}': {ex.Message}");
            return new CodeLensResultDto(Array.Empty<CodeLensDto>(), $"error: {ex.Message}");
        }
    }

    private static ISymbol? SymbolAtPosition(SemanticModel model, int position)
    {
        var token = model.SyntaxTree.GetRoot().FindToken(position);
        var parent = token.Parent;
        if (parent is not null)
        {
            var declared = model.GetDeclaredSymbol(parent);
            if (declared is not null)
            {
                return declared;
            }
            var info = model.GetSymbolInfo(parent);
            if (info.Symbol is not null)
            {
                return info.Symbol;
            }
            if (info.CandidateSymbols.Length > 0)
            {
                return info.CandidateSymbols[0];
            }
        }
        for (var node = parent?.Parent; node is not null; node = node.Parent)
        {
            var declared = model.GetDeclaredSymbol(node);
            if (declared is not null)
            {
                return declared;
            }
        }
        return null;
    }

    private async Task<object> ReferencesAsync(Solution? solution, string? root, string path, int line, int character)
    {
        if (solution is null || !solution.Projects.Any())
        {
            return new ReferencesResultDto(null, null, 0, null, Array.Empty<ReferenceGroupDto>(), false, "noSolution");
        }
        if (string.IsNullOrWhiteSpace(path) || !IsExtension(path, ".cs"))
        {
            return new ReferencesResultDto(null, null, 0, null, Array.Empty<ReferenceGroupDto>(), false, "unsupportedLanguage");
        }
        var fullPath = SafeFullPath(path);
        var document = FindDocument(solution, path);
        if (document is null)
        {
            return new ReferencesResultDto(null, null, 0, null, Array.Empty<ReferenceGroupDto>(), false, "notInWorkspace");
        }

        try
        {
            var text = await document.GetTextAsync();
            if (text.Lines.Count == 0)
            {
                return new ReferencesResultDto(null, null, 0, null, Array.Empty<ReferenceGroupDto>(), false, "noSymbol");
            }
            line = Math.Clamp(line, 0, text.Lines.Count - 1);
            var textLine = text.Lines[line];
            var position = textLine.Start + Math.Clamp(character, 0, textLine.Span.Length);
            var model = await document.GetSemanticModelAsync();
            if (model is null)
            {
                return new ReferencesResultDto(null, null, 0, null, Array.Empty<ReferenceGroupDto>(), false, "noSymbol");
            }

            var symbol = SymbolAtPosition(model, position);
            if (symbol is IAliasSymbol alias)
            {
                symbol = alias.Target;
            }
            if (symbol is IMethodSymbol { MethodKind: MethodKind.Constructor or MethodKind.StaticConstructor, ContainingType: { } type })
            {
                symbol = type;
            }
            if (symbol is null)
            {
                return new ReferencesResultDto(null, null, 0, null, Array.Empty<ReferenceGroupDto>(), false, "noSymbol");
            }

            var display = symbol.ToDisplayString(SymbolDisplayFormat.CSharpErrorMessageFormat);
            var sourceSymbol = symbol;
            try
            {
                var source = await SymbolFinder.FindSourceDefinitionAsync(symbol, solution, CancellationToken.None);
                if (source is not null)
                {
                    sourceSymbol = source;
                }
            }
            catch (Exception ex)
            {
                Log($"FindSourceDefinitionAsync failed for '{display}': {ex.Message}");
            }

            var sourceLocations = sourceSymbol.Locations.Where(l => l.IsInSource).ToArray();
            if (sourceLocations.Length == 0)
            {
                var reason = symbol.Locations.Any(l => l.IsInMetadata) || sourceSymbol.Locations.Any(l => l.IsInMetadata)
                    ? "metadata"
                    : "noSymbol";
                return new ReferencesResultDto(
                    display,
                    KindOf(sourceSymbol),
                    0,
                    null,
                    Array.Empty<ReferenceGroupDto>(),
                    false,
                    reason);
            }

            var firstLocation = sourceLocations[0];
            var firstSpan = firstLocation.GetLineSpan();
            var declaration = new LocationDto(
                SafeFullPath(firstSpan.Path),
                firstSpan.StartLinePosition.Line,
                firstSpan.StartLinePosition.Character,
                firstSpan.EndLinePosition.Line,
                firstSpan.EndLinePosition.Character);

            var declarations = DeclarationSpans(sourceSymbol);
            var groupsMap = new Dictionary<string, List<ReferenceItemDto>>(StringComparer.OrdinalIgnoreCase);
            var texts = new Dictionary<string, SourceText>(StringComparer.OrdinalIgnoreCase);
            var missing = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
            var total = 0;

            var referenced = await SymbolFinder.FindReferencesAsync(sourceSymbol, solution, CancellationToken.None);
            foreach (var group in referenced)
            {
                foreach (var reference in group.Locations)
                {
                    if (reference.IsImplicit || !reference.Location.IsInSource)
                    {
                        continue;
                    }
                    var tree = reference.Location.SourceTree;
                    if (tree is null || string.IsNullOrEmpty(tree.FilePath) || !IsExtension(tree.FilePath, ".cs"))
                    {
                        continue;
                    }
                    var refDocument = solution.GetDocument(tree);
                    if (refDocument is null)
                    {
                        continue;
                    }
                    var refPath = SafeFullPath(refDocument.FilePath);
                    if (string.IsNullOrEmpty(refPath))
                    {
                        continue;
                    }
                    if (declarations.Contains((refPath, reference.Location.SourceSpan.Start, reference.Location.SourceSpan.End)))
                    {
                        continue;
                    }
                    if (!File.Exists(refPath))
                    {
                        if (missing.Add(refPath))
                        {
                            Log($"references skipped missing file '{refPath}'.");
                        }
                        continue;
                    }
                    if (!texts.TryGetValue(refPath, out var refText))
                    {
                        refText = await refDocument.GetTextAsync();
                        texts[refPath] = refText;
                    }
                    var span = reference.Location.GetLineSpan();
                    var refLine = span.StartLinePosition.Line;
                    var lineText = refLine >= 0 && refLine < refText.Lines.Count
                        ? refText.Lines[refLine].ToString()
                        : string.Empty;
                    var item = new ReferenceItemDto(
                        refLine,
                        span.StartLinePosition.Character,
                        span.EndLinePosition.Line,
                        span.EndLinePosition.Character,
                        lineText);
                    if (!groupsMap.TryGetValue(refPath, out var items))
                    {
                        items = new List<ReferenceItemDto>();
                        groupsMap[refPath] = items;
                    }
                    items.Add(item);
                    total++;
                }
            }

            var paths = groupsMap.Keys
                .OrderBy(p => string.Equals(p, fullPath, StringComparison.OrdinalIgnoreCase) ? 0 : 1)
                .ThenBy(p => RelativePathOf(root, p), StringComparer.OrdinalIgnoreCase)
                .ToList();

            var resultGroups = new List<ReferenceGroupDto>();
            var shown = 0;
            var truncated = false;
            foreach (var groupPath in paths)
            {
                var items = groupsMap[groupPath]
                    .OrderBy(i => i.Line)
                    .ThenBy(i => i.Col)
                    .ToList();
                var kept = new List<ReferenceItemDto>();
                foreach (var item in items)
                {
                    if (shown >= MaxReferences)
                    {
                        truncated = true;
                        break;
                    }
                    kept.Add(item);
                    shown++;
                }
                if (kept.Count > 0)
                {
                    resultGroups.Add(new ReferenceGroupDto(
                        groupPath,
                        RelativePathOf(root, groupPath),
                        kept.ToArray()));
                }
                if (truncated)
                {
                    break;
                }
            }

            var name = string.IsNullOrEmpty(sourceSymbol.Name) ? display : sourceSymbol.Name;
            return new ReferencesResultDto(
                name,
                KindOf(sourceSymbol),
                total,
                declaration,
                resultGroups.ToArray(),
                truncated,
                null);
        }
        catch (Exception ex)
        {
            Log($"references failed for '{path}': {ex.Message}");
            return new ReferencesResultDto(null, null, 0, null, Array.Empty<ReferenceGroupDto>(), false, $"error: {ex.Message}");
        }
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
