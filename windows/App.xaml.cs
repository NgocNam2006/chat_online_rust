using Microsoft.UI.Xaml;
using System.Reflection;

namespace ChatOnlineRust;

public partial class App : Application
{
    private Window? _window;

    public static string GetBuildMetadata(string key, string fallback = "")
    {
        var attrs = typeof(App).Assembly.GetCustomAttributes<AssemblyMetadataAttribute>();
        foreach (var attr in attrs)
        {
            if (attr.Key == key && !string.IsNullOrWhiteSpace(attr.Value))
                return attr.Value;
        }
        return fallback;
    }

    public App()
    {
        InitializeComponent();
    }

    protected override void OnLaunched(LaunchActivatedEventArgs args)
    {
        _window = new MainWindow();
        _window.Activate();
    }
}
