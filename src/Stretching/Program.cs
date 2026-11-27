using System.Threading;
using System.Windows.Forms;

namespace Stretching;

internal static class Program
{
    private const string SingleInstanceMutexName = @"Local\Stretching.SingleInstance";

    [STAThread]
    private static void Main()
    {
        ApplicationConfiguration.Initialize();

        using var mutex = new Mutex(true, SingleInstanceMutexName, out bool createdNew);
        if (!createdNew)
        {
            MessageBox.Show(
                "Stretching is already running in the notification area.",
                "Stretching",
                MessageBoxButtons.OK,
                MessageBoxIcon.Information);
            return;
        }

        using var context = new TrayAppContext();
        Application.Run(context);
    }
}
