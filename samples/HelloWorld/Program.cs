using System.Text;

namespace HelloWorld;

public static class Program
{
    private static readonly string[] Names = ["Visual", "Code", "Sharp"];

    public static void Main(string[] args)
    {
        var builder = new StringBuilder();
        foreach (var name in Names)
        {
            builder.Append(name).Append(' ');
        }

        int total = Add(40, 2);
        Console.WriteLine(builder.ToString());
        Console.WriteLine($"Hola desde {total}!");
    }

    public static int Add(int a, int b)
    {
        return a + b;
    }
}
