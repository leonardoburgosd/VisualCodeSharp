using System.Globalization;
using System.Reflection;
using System.Text.Json;
using Microsoft.CodeAnalysis;
using Microsoft.CodeAnalysis.CSharp;
using Microsoft.CodeAnalysis.CSharp.Syntax;
using Microsoft.CodeAnalysis.Completion;
using Microsoft.CodeAnalysis.Diagnostics;
using Microsoft.CodeAnalysis.FindSymbols;
using Microsoft.CodeAnalysis.Formatting;
using Microsoft.CodeAnalysis.MSBuild;
using Microsoft.CodeAnalysis.Rename;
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

public sealed record TextEditDto(
    int StartLine,
    int StartCol,
    int EndLine,
    int EndCol,
    string NewText);

public sealed record FileEditsDto(
    string Path,
    TextEditDto[] Edits);

public sealed record CodeActionDto(
    string Title,
    string Kind,
    FileEditsDto[] Files);

public sealed record CodeActionsResultDto(
    CodeActionDto[] Actions,
    string? Reason);

public sealed record PrepareRenameDto(
    bool Ok,
    int StartLine,
    int StartCol,
    int EndLine,
    int EndCol,
    string? Placeholder,
    string? Reason);

public sealed record RenameResultDto(
    bool Ok,
    FileEditsDto[] Files,
    string? Reason);

public sealed record CallHierarchyItemDto(
    string Symbol,
    string Path,
    string RelativePath,
    int Line,
    int Col,
    int EndLine,
    int EndCol,
    string LineText);

public sealed record CallHierarchyResultDto(
    string? Symbol,
    string? Kind,
    CallHierarchyItemDto[] Calls,
    string? Reason);

public sealed record UnusedImportDto(
    int StartLine,
    int StartCol,
    int EndLine,
    int EndCol,
    string? Code);

public sealed record UnusedImportsResultDto(
    UnusedImportDto[] Ranges,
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
        if (method is "textDocument/codeLens"
            or "textDocument/unusedImports"
            or "textDocument/references"
            or "textDocument/prepareRename"
            or "textDocument/rename"
            or "textDocument/incomingCalls"
            or "textDocument/outgoingCalls")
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

            return method switch
            {
                "textDocument/codeLens" => await CodeLensAsync(snapshot, GetString(p, "path")),
                "textDocument/unusedImports" => await UnusedImportsAsync(snapshot, GetString(p, "path")),
                "textDocument/references" => await ReferencesAsync(
                    snapshot,
                    root,
                    GetString(p, "path"),
                    GetInt(p, "line"),
                    GetInt(p, "character")),
                "textDocument/prepareRename" => await PrepareRenameAsync(
                    snapshot,
                    GetString(p, "path"),
                    GetInt(p, "line"),
                    GetInt(p, "character")),
                "textDocument/rename" => await RenameAsync(
                    snapshot,
                    GetString(p, "path"),
                    GetInt(p, "line"),
                    GetInt(p, "character"),
                    GetString(p, "newName")),
                "textDocument/incomingCalls" => await IncomingCallsAsync(
                    snapshot,
                    root,
                    GetString(p, "path"),
                    GetInt(p, "line"),
                    GetInt(p, "character")),
                "textDocument/outgoingCalls" => await OutgoingCallsAsync(
                    snapshot,
                    root,
                    GetString(p, "path"),
                    GetInt(p, "line"),
                    GetInt(p, "character")),
                _ => null,
            };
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
                "textDocument/cleanup" => await CleanupDocumentAsync(GetString(p, "path")),
                "textDocument/codeAction" => await CodeActionsAsync(
                    GetString(p, "path"),
                    GetInt(p, "line"),
                    GetInt(p, "character"),
                    GetInt(p, "endLine"),
                    GetInt(p, "endCharacter")),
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

    // ------------------------------------------------------------------ unused imports (spec 082)

    private static readonly Lazy<DiagnosticAnalyzer[]> Ide0005Analyzers = new(FindIde0005Analyzers);

    private static DiagnosticAnalyzer[] FindIde0005Analyzers()
    {
        var result = new List<DiagnosticAnalyzer>();
        var seen = new HashSet<Type>();
        var assemblies = new List<Assembly>();
        foreach (var name in new[]
                 {
                     "Microsoft.CodeAnalysis.Features",
                     "Microsoft.CodeAnalysis.CSharp.Features",
                     "Microsoft.CodeAnalysis.Workspaces",
                 })
        {
            try
            {
                assemblies.Add(Assembly.Load(name));
            }
            catch
            {
                // The assembly is optional; skip it.
            }
        }
        foreach (var loaded in AppDomain.CurrentDomain.GetAssemblies())
        {
            if (loaded.GetName().Name?.StartsWith("Microsoft.CodeAnalysis", StringComparison.Ordinal) == true &&
                !assemblies.Contains(loaded))
            {
                assemblies.Add(loaded);
            }
        }
        foreach (var assembly in assemblies)
        {
            Type[] types;
            try
            {
                types = assembly.GetTypes();
            }
            catch (ReflectionTypeLoadException ex)
            {
                types = ex.Types.Where(t => t is not null).Cast<Type>().ToArray();
            }
            catch
            {
                continue;
            }
            foreach (var type in types)
            {
                if (type.IsAbstract || !typeof(DiagnosticAnalyzer).IsAssignableFrom(type) || !seen.Add(type))
                {
                    continue;
                }
                if (type.GetCustomAttributes(typeof(DiagnosticAnalyzerAttribute), false).Length == 0)
                {
                    continue;
                }
                try
                {
                    if (Activator.CreateInstance(type) is DiagnosticAnalyzer analyzer &&
                        analyzer.SupportedDiagnostics.Any(d => d.Id == "IDE0005"))
                    {
                        result.Add(analyzer);
                    }
                }
                catch
                {
                    // The analyzer needs a different constructor; skip it.
                }
            }
        }
        return result.ToArray();
    }

    private static bool IsIde0005Disabled(Compilation compilation, SyntaxTree tree)
    {
        try
        {
            var provider = compilation.Options.SyntaxTreeOptionsProvider;
            if (provider is null)
            {
                return false;
            }
            if (provider.TryGetDiagnosticValue(tree, "IDE0005", CancellationToken.None, out var severity) &&
                severity == ReportDiagnostic.Suppress)
            {
                return true;
            }
            if (provider.TryGetGlobalDiagnosticValue("IDE0005", CancellationToken.None, out var globalSeverity) &&
                globalSeverity == ReportDiagnostic.Suppress)
            {
                return true;
            }
        }
        catch
        {
            // Analyzer configuration is optional.
        }
        return false;
    }

    private async Task<object> UnusedImportsAsync(Solution? solution, string path)
    {
        if (solution is null || !solution.Projects.Any())
        {
            return new UnusedImportsResultDto(Array.Empty<UnusedImportDto>(), "noSolution");
        }
        if (string.IsNullOrWhiteSpace(path) || !IsExtension(path, ".cs"))
        {
            return new UnusedImportsResultDto(Array.Empty<UnusedImportDto>(), "unsupportedLanguage");
        }
        var document = FindDocument(solution, path);
        if (document is null)
        {
            return new UnusedImportsResultDto(Array.Empty<UnusedImportDto>(), "notInWorkspace");
        }

        try
        {
            var root = await document.GetSyntaxRootAsync();
            var text = await document.GetTextAsync();
            var tree = await document.GetSyntaxTreeAsync();
            var model = await document.GetSemanticModelAsync();
            if (root is null || model is null || tree is null)
            {
                return new UnusedImportsResultDto(Array.Empty<UnusedImportDto>(), "noSymbol");
            }

            var usingNodes = root.DescendantNodes().OfType<UsingDirectiveSyntax>().ToList();
            var errorSpans = model.GetDiagnostics()
                .Where(d => d.Severity == DiagnosticSeverity.Error && d.Location.IsInSource)
                .Select(d => d.Location.SourceSpan)
                .ToList();
            bool HasError(UsingDirectiveSyntax node) =>
                errorSpans.Any(span => span.IntersectsWith(node.Span));

            var directives = new List<UsingDirectiveSyntax>();
            var codeBySpan = new Dictionary<(int Start, int End), string>();

            // IDE0005 can group several adjacent unused directives in one
            // diagnostic, so every `using` that intersects the diagnostic span
            // is marked.
            void AddIntersecting(Diagnostic diagnostic, string code)
            {
                if (!diagnostic.Location.IsInSource || diagnostic.Location.SourceTree != tree)
                {
                    return;
                }
                foreach (var node in usingNodes)
                {
                    if (!node.Span.IntersectsWith(diagnostic.Location.SourceSpan) || HasError(node))
                    {
                        continue;
                    }
                    var span = node.Span;
                    if (codeBySpan.TryAdd((span.Start, span.End), code))
                    {
                        directives.Add(node);
                    }
                }
            }

            // Primary criterion: IDE0005 (Roslyn style analyzer) with the
            // Unnecessary tag, the same diagnostic Visual Studio uses to fade
            // unused usings.
            var ideAvailable = false;
            var analyzers = Ide0005Analyzers.Value;
            if (analyzers.Length > 0)
            {
                var compilation = await document.Project.GetCompilationAsync();
                if (compilation is not null && !IsIde0005Disabled(compilation, tree))
                {
                    var withAnalyzers = compilation.WithAnalyzers(
                        System.Collections.Immutable.ImmutableArray.Create(analyzers));
                    var analyzerDiagnostics = await withAnalyzers.GetAnalyzerDiagnosticsAsync();
                    ideAvailable = true;
                    foreach (var diagnostic in analyzerDiagnostics)
                    {
                        if (diagnostic.Id != "IDE0005" || !diagnostic.Location.IsInSource)
                        {
                            continue;
                        }
                        if (!diagnostic.Descriptor.CustomTags.Contains(WellKnownDiagnosticTags.Unnecessary))
                        {
                            continue;
                        }
                        AddIntersecting(diagnostic, "IDE0005");
                    }
                }
            }

            // Fallback: CS8019 (hidden compiler diagnostic) only when IDE0005
            // is not available.
            if (!ideAvailable)
            {
                foreach (var diagnostic in model.GetDiagnostics())
                {
                    if (diagnostic.Id != "CS8019")
                    {
                        continue;
                    }
                    AddIntersecting(diagnostic, "CS8019");
                }
            }

            var ranges = directives
                .OrderBy(n => n.SpanStart)
                .Select(node =>
                {
                    var start = text.Lines.GetLinePosition(node.Span.Start);
                    var end = text.Lines.GetLinePosition(node.Span.End);
                    var code = codeBySpan.TryGetValue((node.Span.Start, node.Span.End), out var found)
                        ? found
                        : "IDE0005";
                    return new UnusedImportDto(
                        start.Line,
                        start.Character,
                        end.Line,
                        end.Character,
                        code);
                })
                .ToArray();
            return new UnusedImportsResultDto(ranges, null);
        }
        catch (Exception ex)
        {
            Log($"unusedImports failed for '{path}': {ex.Message}");
            return new UnusedImportsResultDto(Array.Empty<UnusedImportDto>(), $"error: {ex.Message}");
        }
    }

    // ------------------------------------------------------------------ cleanup (spec 078)

    private async Task<object> CleanupDocumentAsync(string path)
    {
        try
        {
            var document = FindDocument(path);
            if (document is null)
            {
                return new FormatDto(false, false, null, "notInWorkspace");
            }

            var original = await document.GetTextAsync();
            var working = document;

            // Elimina directivas `using` sin usar reportadas por Roslyn (CS8019).
            var model = await working.GetSemanticModelAsync();
            var root = await working.GetSyntaxRootAsync();
            if (model is not null && root is not null)
            {
                var unusedUsings = model.GetDiagnostics()
                    .Where(d => d.Id == "CS8019")
                    .Select(d => root.FindNode(d.Location.SourceSpan) as UsingDirectiveSyntax
                        ?? root.FindNode(d.Location.SourceSpan).FirstAncestorOrSelf<UsingDirectiveSyntax>())
                    .Where(u => u is not null)
                    .Cast<UsingDirectiveSyntax>()
                    .Distinct()
                    .ToList();
                if (unusedUsings.Count > 0)
                {
                    var newRoot = root.RemoveNodes(unusedUsings, SyntaxRemoveOptions.KeepExteriorTrivia);
                    if (newRoot is not null)
                    {
                        working = working.WithSyntaxRoot(newRoot);
                    }
                }
            }

            var formatted = await Formatter.FormatAsync(
                working,
                options: null,
                cancellationToken: CancellationToken.None);
            var formattedText = (await formatted.GetTextAsync()).ToString();
            var changed = !string.Equals(original.ToString(), formattedText, StringComparison.Ordinal);
            return new FormatDto(true, changed, formattedText, null);
        }
        catch (Exception ex)
        {
            Log($"cleanup failed for '{path}': {ex.Message}");
            return new FormatDto(false, false, null, ex.Message);
        }
    }

    // ------------------------------------------------------------------ code actions (spec 078)

    private async Task<object> CodeActionsAsync(
        string path,
        int startLine,
        int startCol,
        int endLine,
        int endCol)
    {
        try
        {
            var document = FindDocument(path);
            if (document is null)
            {
                return new CodeActionsResultDto(Array.Empty<CodeActionDto>(), "notInWorkspace");
            }

            var fullPath = Path.GetFullPath(path);
            var text = await document.GetTextAsync();
            var root = await document.GetSyntaxRootAsync();
            var model = await document.GetSemanticModelAsync();
            if (root is null || model is null)
            {
                return new CodeActionsResultDto(Array.Empty<CodeActionDto>(), null);
            }

            var actions = new List<CodeActionDto>();
            var startPos = ClampPosition(text, startLine, startCol);
            var endPos = ClampPosition(text, endLine, endCol);
            if (endPos < startPos)
            {
                (startPos, endPos) = (endPos, startPos);
            }
            var requestSpan = TextSpan.FromBounds(startPos, endPos);

            // 1) Correcciones rápidas basadas en diagnósticos de la línea.
            var lineRange = text.Lines[Math.Clamp(startLine, 0, Math.Max(0, text.Lines.Count - 1))];
            var lineDiags = model.GetDiagnostics()
                .Where(d =>
                {
                    var ls = d.Location.GetLineSpan();
                    return ls.StartLinePosition.Line <= endLine && ls.EndLinePosition.Line >= startLine;
                })
                .ToList();

            foreach (var diag in lineDiags)
            {
                if (diag.Id == "CS1002")
                {
                    var insertPos = text.Lines.GetLinePosition(diag.Location.SourceSpan.End);
                    actions.Add(new CodeActionDto(
                        "Add missing ';'",
                        "quickfix",
                        new[]
                        {
                            new FileEditsDto(fullPath, new[]
                            {
                                new TextEditDto(insertPos.Line, insertPos.Character, insertPos.Line, insertPos.Character, ";")
                            })
                        }));
                }
                else if (diag.Id == "CS8019")
                {
                    var usingNode = root.FindNode(diag.Location.SourceSpan) as UsingDirectiveSyntax
                        ?? root.FindNode(diag.Location.SourceSpan).FirstAncestorOrSelf<UsingDirectiveSyntax>();
                    if (usingNode is not null)
                    {
                        var removeSpan = usingNode.FullSpan;
                        var s = text.Lines.GetLinePosition(removeSpan.Start);
                        var e = text.Lines.GetLinePosition(removeSpan.End);
                        actions.Add(new CodeActionDto(
                            "Remove unnecessary using",
                            "quickfix",
                            new[]
                            {
                                new FileEditsDto(fullPath, new[]
                                {
                                    new TextEditDto(s.Line, s.Character, e.Line, e.Character, string.Empty)
                                })
                            }));
                    }
                }
            }

            // 2) Variable temporal en línea (Inline temporary variable).
            var token = root.FindToken(startPos);
            var declarator = token.Parent?.FirstAncestorOrSelf<VariableDeclaratorSyntax>();
            if (declarator?.Initializer is not null
                && declarator.Parent is VariableDeclarationSyntax varDecl
                && varDecl.Variables.Count == 1
                && varDecl.Parent is LocalDeclarationStatementSyntax localStmt
                && localStmt.Parent is BlockSyntax block)
            {
                if (model.GetDeclaredSymbol(declarator) is ILocalSymbol localSym)
                {
                    var refs = block.DescendantNodes()
                        .OfType<IdentifierNameSyntax>()
                        .Where(id => id.SpanStart > localStmt.Span.End
                            && SymbolEqualityComparer.Default.Equals(model.GetSymbolInfo(id).Symbol, localSym))
                        .ToList();
                    if (refs.Count == 1)
                    {
                        var targetRef = refs[0];
                        var exprText = declarator.Initializer.Value.ToString();
                        var stmtSpan = localStmt.FullSpan;
                        var s1 = text.Lines.GetLinePosition(stmtSpan.Start);
                        var e1 = text.Lines.GetLinePosition(stmtSpan.End);
                        var s2 = text.Lines.GetLinePosition(targetRef.SpanStart);
                        var e2 = text.Lines.GetLinePosition(targetRef.Span.End);
                        actions.Add(new CodeActionDto(
                            "Inline temporary variable",
                            "refactor.inline",
                            new[]
                            {
                                new FileEditsDto(fullPath, new[]
                                {
                                    new TextEditDto(s2.Line, s2.Character, e2.Line, e2.Character, exprText),
                                    new TextEditDto(s1.Line, s1.Character, e1.Line, e1.Character, string.Empty),
                                })
                            }));
                    }
                }
            }

            // 3) Extraer método (Extract method…) cuando hay una selección de sentencias.
            if (!requestSpan.IsEmpty)
            {
                var selectedStmts = root.DescendantNodes()
                    .OfType<StatementSyntax>()
                    .Where(st => st is not BlockSyntax
                        && st.SpanStart >= requestSpan.Start - 2
                        && st.Span.End <= requestSpan.End + 2
                        && st.Parent is BlockSyntax)
                    .ToList();
                var enclosingBlock = selectedStmts.FirstOrDefault()?.Parent as BlockSyntax;
                var enclosingMethod = enclosingBlock?.FirstAncestorOrSelf<MethodDeclarationSyntax>();
                if (selectedStmts.Count > 0
                    && enclosingMethod is not null
                    && selectedStmts.All(st => st.Parent == enclosingBlock))
                {
                    var first = selectedStmts[0];
                    var last = selectedStmts[^1];
                    var isStatic = enclosingMethod.Modifiers.Any(SyntaxKind.StaticKeyword);
                    var indent = GetLeadingWhitespace(text, text.Lines.GetLineFromPosition(first.SpanStart).LineNumber);
                    var methodIndent = GetLeadingWhitespace(text, text.Lines.GetLineFromPosition(enclosingMethod.SpanStart).LineNumber);
                    var bodyText = text.GetSubText(TextSpan.FromBounds(first.SpanStart, last.Span.End)).ToString();
                    var callLine = $"{indent}ExtractedMethod();";
                    var newMethod =
                        $"\n\n{methodIndent}private {(isStatic ? "static " : string.Empty)}void ExtractedMethod()\n" +
                        $"{methodIndent}{{\n" +
                        $"{indent}{bodyText}\n" +
                        $"{methodIndent}}}";

                    var callStart = text.Lines.GetLinePosition(first.SpanStart);
                    var callEnd = text.Lines.GetLinePosition(last.Span.End);
                    var methodEnd = text.Lines.GetLinePosition(enclosingMethod.Span.End);
                    actions.Add(new CodeActionDto(
                        "Extract method…",
                        "refactor.extract",
                        new[]
                        {
                            new FileEditsDto(fullPath, new[]
                            {
                                new TextEditDto(methodEnd.Line, methodEnd.Character, methodEnd.Line, methodEnd.Character, newMethod),
                                new TextEditDto(callStart.Line, callStart.Character, callEnd.Line, callEnd.Character, callLine.TrimStart()),
                            })
                        }));
                }
            }

            // Evita duplicados por título.
            var deduped = actions
                .GroupBy(a => a.Title, StringComparer.Ordinal)
                .Select(g => g.First())
                .ToArray();
            return new CodeActionsResultDto(deduped, null);
        }
        catch (Exception ex)
        {
            Log($"codeAction failed for '{path}': {ex.Message}");
            return new CodeActionsResultDto(Array.Empty<CodeActionDto>(), ex.Message);
        }
    }

    // ------------------------------------------------------------------ rename (spec 078)

    private async Task<object> PrepareRenameAsync(
        Solution? snapshot,
        string path,
        int line,
        int col)
    {
        if (snapshot is null)
        {
            return new PrepareRenameDto(false, 0, 0, 0, 0, null, "noWorkspace");
        }
        try
        {
            var document = FindDocument(snapshot, path);
            if (document is null)
            {
                return new PrepareRenameDto(false, 0, 0, 0, 0, null, "notInWorkspace");
            }
            var text = await document.GetTextAsync();
            var pos = ClampPosition(text, line, col);
            var symbol = await SymbolFinder.FindSymbolAtPositionAsync(document, pos);
            if (symbol is null)
            {
                return new PrepareRenameDto(false, 0, 0, 0, 0, null, "No hay ningún símbolo renombrable en el cursor");
            }
            if (!symbol.Locations.Any(l => l.IsInSource))
            {
                return new PrepareRenameDto(false, 0, 0, 0, 0, null, "El símbolo está definido en metadatos");
            }
            var root = await document.GetSyntaxRootAsync();
            if (root is null)
            {
                return new PrepareRenameDto(false, 0, 0, 0, 0, null, "No se pudo leer el árbol sintáctico");
            }
            var token = root.FindToken(pos);
            var ls = text.Lines.GetLinePositionSpan(token.Span);
            return new PrepareRenameDto(
                true,
                ls.Start.Line,
                ls.Start.Character,
                ls.End.Line,
                ls.End.Character,
                symbol.Name,
                null);
        }
        catch (Exception ex)
        {
            Log($"prepareRename failed for '{path}': {ex.Message}");
            return new PrepareRenameDto(false, 0, 0, 0, 0, null, ex.Message);
        }
    }

    private async Task<object> RenameAsync(
        Solution? snapshot,
        string path,
        int line,
        int col,
        string newName)
    {
        if (snapshot is null)
        {
            return new RenameResultDto(false, Array.Empty<FileEditsDto>(), "noWorkspace");
        }
        if (string.IsNullOrWhiteSpace(newName))
        {
            return new RenameResultDto(false, Array.Empty<FileEditsDto>(), "El nuevo nombre no puede estar vacío");
        }
        try
        {
            var document = FindDocument(snapshot, path);
            if (document is null)
            {
                return new RenameResultDto(false, Array.Empty<FileEditsDto>(), "notInWorkspace");
            }
            var text = await document.GetTextAsync();
            var pos = ClampPosition(text, line, col);
            var symbol = await SymbolFinder.FindSymbolAtPositionAsync(document, pos);
            if (symbol is null || !symbol.Locations.Any(l => l.IsInSource))
            {
                return new RenameResultDto(false, Array.Empty<FileEditsDto>(), "No se puede renombrar este símbolo");
            }

            var updatedSolution = await Renamer.RenameSymbolAsync(
                snapshot,
                symbol,
                new SymbolRenameOptions(),
                newName.Trim());
            var changes = updatedSolution.GetChanges(snapshot);
            var files = new List<FileEditsDto>();
            foreach (var projChanges in changes.GetProjectChanges())
            {
                foreach (var docId in projChanges.GetChangedDocuments())
                {
                    var oldDoc = snapshot.GetDocument(docId);
                    var newDoc = updatedSolution.GetDocument(docId);
                    if (oldDoc?.FilePath is null || newDoc is null)
                    {
                        continue;
                    }
                    var oldText = await oldDoc.GetTextAsync();
                    var textChanges = await newDoc.GetTextChangesAsync(oldDoc);
                    var edits = textChanges
                        .OrderByDescending(c => c.Span.Start)
                        .Select(c =>
                        {
                            var s = oldText.Lines.GetLinePosition(c.Span.Start);
                            var e = oldText.Lines.GetLinePosition(c.Span.End);
                            return new TextEditDto(s.Line, s.Character, e.Line, e.Character, c.NewText ?? string.Empty);
                        })
                        .ToArray();
                    if (edits.Length > 0)
                    {
                        files.Add(new FileEditsDto(Path.GetFullPath(oldDoc.FilePath), edits));
                    }
                }
            }

            return new RenameResultDto(true, files.ToArray(), null);
        }
        catch (Exception ex)
        {
            Log($"rename failed for '{path}': {ex.Message}");
            return new RenameResultDto(false, Array.Empty<FileEditsDto>(), ex.Message);
        }
    }

    // ------------------------------------------------------------------ call hierarchy (spec 078)

    private async Task<object> IncomingCallsAsync(
        Solution? snapshot,
        string? root,
        string path,
        int line,
        int col)
    {
        if (snapshot is null)
        {
            return new CallHierarchyResultDto(null, null, Array.Empty<CallHierarchyItemDto>(), "noWorkspace");
        }
        try
        {
            var document = FindDocument(snapshot, path);
            if (document is null)
            {
                return new CallHierarchyResultDto(null, null, Array.Empty<CallHierarchyItemDto>(), "notInWorkspace");
            }
            var text = await document.GetTextAsync();
            var pos = ClampPosition(text, line, col);
            var symbol = await SymbolFinder.FindSymbolAtPositionAsync(document, pos);
            if (symbol is null)
            {
                return new CallHierarchyResultDto(null, null, Array.Empty<CallHierarchyItemDto>(), "noSymbol");
            }
            var callers = await SymbolFinder.FindCallersAsync(symbol, snapshot);
            var items = new List<CallHierarchyItemDto>();
            foreach (var caller in callers)
            {
                if (!caller.IsDirect)
                {
                    continue;
                }
                foreach (var loc in caller.Locations)
                {
                    if (!loc.IsInSource || loc.SourceTree?.FilePath is null)
                    {
                        continue;
                    }
                    var refPath = Path.GetFullPath(loc.SourceTree.FilePath);
                    var refText = await loc.SourceTree.GetTextAsync();
                    var span = loc.GetLineSpan();
                    var rLine = span.StartLinePosition.Line;
                    var lineText = rLine >= 0 && rLine < refText.Lines.Count
                        ? refText.Lines[rLine].ToString().Trim()
                        : string.Empty;
                    items.Add(new CallHierarchyItemDto(
                        caller.CallingSymbol.Name,
                        refPath,
                        RelativePathOf(root, refPath),
                        rLine,
                        span.StartLinePosition.Character,
                        span.EndLinePosition.Line,
                        span.EndLinePosition.Character,
                        lineText));
                    if (items.Count >= MaxReferences)
                    {
                        break;
                    }
                }
                if (items.Count >= MaxReferences)
                {
                    break;
                }
            }
            return new CallHierarchyResultDto(symbol.Name, KindOf(symbol), items.ToArray(), null);
        }
        catch (Exception ex)
        {
            Log($"incomingCalls failed for '{path}': {ex.Message}");
            return new CallHierarchyResultDto(null, null, Array.Empty<CallHierarchyItemDto>(), ex.Message);
        }
    }

    private async Task<object> OutgoingCallsAsync(
        Solution? snapshot,
        string? root,
        string path,
        int line,
        int col)
    {
        if (snapshot is null)
        {
            return new CallHierarchyResultDto(null, null, Array.Empty<CallHierarchyItemDto>(), "noWorkspace");
        }
        try
        {
            var document = FindDocument(snapshot, path);
            if (document is null)
            {
                return new CallHierarchyResultDto(null, null, Array.Empty<CallHierarchyItemDto>(), "notInWorkspace");
            }
            var text = await document.GetTextAsync();
            var pos = ClampPosition(text, line, col);
            var symbol = await SymbolFinder.FindSymbolAtPositionAsync(document, pos);
            if (symbol is null)
            {
                return new CallHierarchyResultDto(null, null, Array.Empty<CallHierarchyItemDto>(), "noSymbol");
            }

            var items = new List<CallHierarchyItemDto>();
            foreach (var syntaxRef in symbol.DeclaringSyntaxReferences)
            {
                var node = await syntaxRef.GetSyntaxAsync();
                var declDoc = snapshot.GetDocument(syntaxRef.SyntaxTree);
                if (declDoc?.FilePath is null)
                {
                    continue;
                }
                var declModel = await declDoc.GetSemanticModelAsync();
                if (declModel is null)
                {
                    continue;
                }
                var declText = await declDoc.GetTextAsync();
                var declPath = Path.GetFullPath(declDoc.FilePath);
                foreach (var call in node.DescendantNodes().Where(n =>
                    n is InvocationExpressionSyntax or ObjectCreationExpressionSyntax))
                {
                    var callee = declModel.GetSymbolInfo(call).Symbol;
                    if (callee is null)
                    {
                        continue;
                    }
                    var span = call.GetLocation().GetLineSpan();
                    var cLine = span.StartLinePosition.Line;
                    var lineText = cLine >= 0 && cLine < declText.Lines.Count
                        ? declText.Lines[cLine].ToString().Trim()
                        : string.Empty;
                    items.Add(new CallHierarchyItemDto(
                        callee.Name,
                        declPath,
                        RelativePathOf(root, declPath),
                        cLine,
                        span.StartLinePosition.Character,
                        span.EndLinePosition.Line,
                        span.EndLinePosition.Character,
                        lineText));
                    if (items.Count >= MaxReferences)
                    {
                        break;
                    }
                }
            }
            return new CallHierarchyResultDto(symbol.Name, KindOf(symbol), items.ToArray(), null);
        }
        catch (Exception ex)
        {
            Log($"outgoingCalls failed for '{path}': {ex.Message}");
            return new CallHierarchyResultDto(null, null, Array.Empty<CallHierarchyItemDto>(), ex.Message);
        }
    }

    private static int ClampPosition(SourceText text, int line, int col)
    {
        if (text.Lines.Count == 0)
        {
            return 0;
        }
        var clampedLine = Math.Clamp(line, 0, text.Lines.Count - 1);
        var lineSpan = text.Lines[clampedLine];
        return Math.Clamp(lineSpan.Start + Math.Max(0, col), lineSpan.Start, lineSpan.End);
    }

    private static string GetLeadingWhitespace(SourceText text, int lineIndex)
    {
        if (lineIndex < 0 || lineIndex >= text.Lines.Count)
        {
            return string.Empty;
        }
        var lineStr = text.Lines[lineIndex].ToString();
        var len = 0;
        while (len < lineStr.Length && (lineStr[len] == ' ' || lineStr[len] == '\t'))
        {
            len++;
        }
        return lineStr[..len];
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
