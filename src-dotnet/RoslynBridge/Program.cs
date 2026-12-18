using System.Text;
using System.Text.Json;
using System.Text.Json.Serialization;
using VisualCodeSharp.RoslynBridge;

// JSON-RPC 2.0 over stdio, one JSON document per line.
// stdout is reserved exclusively for protocol messages; diagnostics go to stderr.

Console.InputEncoding = new UTF8Encoding(false);
Console.OutputEncoding = new UTF8Encoding(false);

var jsonOptions = new JsonSerializerOptions
{
    PropertyNamingPolicy = JsonNamingPolicy.CamelCase,
    DefaultIgnoreCondition = JsonIgnoreCondition.WhenWritingNull,
};

var outputLock = new object();

void Send(object payload)
{
    var json = JsonSerializer.Serialize(payload, jsonOptions);
    lock (outputLock)
    {
        Console.Out.WriteLine(json);
        Console.Out.Flush();
    }
}

void Notify(string method, object @params) =>
    Send(new { jsonrpc = "2.0", method, @params });

var service = new BridgeService(Notify);

string? line;
while ((line = Console.ReadLine()) is not null)
{
    if (string.IsNullOrWhiteSpace(line))
    {
        continue;
    }

    long? id = null;
    try
    {
        using var document = JsonDocument.Parse(line);
        var root = document.RootElement;
        var method = root.GetProperty("method").GetString() ?? string.Empty;
        if (root.TryGetProperty("id", out var idElement) && idElement.ValueKind == JsonValueKind.Number)
        {
            id = idElement.GetInt64();
        }

        var @params = root.TryGetProperty("params", out var paramsElement)
            ? paramsElement.Clone()
            : default;

        if (id is null)
        {
            await service.HandleNotificationAsync(method, @params);
            continue;
        }

        try
        {
            var result = await service.HandleRequestAsync(method, @params);
            Send(new { jsonrpc = "2.0", id = id.Value, result });
        }
        catch (Exception ex)
        {
            Console.Error.WriteLine($"[bridge] {method} failed: {ex}");
            Send(new
            {
                jsonrpc = "2.0",
                id = id.Value,
                error = new { code = -32000, message = ex.Message },
            });
        }
    }
    catch (Exception ex)
    {
        Console.Error.WriteLine($"[bridge] fatal: {ex}");
        if (id is not null)
        {
            Send(new
            {
                jsonrpc = "2.0",
                id = id.Value,
                error = new { code = -32700, message = ex.Message },
            });
        }
    }
}
