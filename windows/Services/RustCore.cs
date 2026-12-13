using System.Runtime.InteropServices;

namespace ChatOnlineRust.Services;

public static class RustCore
{
    private const string DllName = "chat_online_rust.dll";

    [DllImport(DllName, CallingConvention = CallingConvention.Cdecl)]
    private static extern IntPtr rust_engine_version();

    [DllImport(DllName, CallingConvention = CallingConvention.Cdecl)]
    private static extern void rust_free_string(IntPtr ptr);

    [DllImport(DllName, CallingConvention = CallingConvention.Cdecl)]
    [return: MarshalAs(UnmanagedType.I1)]
    private static extern bool rust_verify_totp(
        [MarshalAs(UnmanagedType.LPUTF8Str)] string secret,
        [MarshalAs(UnmanagedType.LPUTF8Str)] string code);

    [DllImport(DllName, CallingConvention = CallingConvention.Cdecl)]
    private static extern IntPtr rust_send_otp_email(
        [MarshalAs(UnmanagedType.LPUTF8Str)] string toEmail,
        [MarshalAs(UnmanagedType.LPUTF8Str)] string code,
        [MarshalAs(UnmanagedType.LPUTF8Str)] string purpose,
        [MarshalAs(UnmanagedType.LPUTF8Str)] string recipientName);

    [DllImport(DllName, CallingConvention = CallingConvention.Cdecl)]
    [return: MarshalAs(UnmanagedType.I1)]
    private static extern bool rust_tienlen_can_beat(
        int[] play, nuint playLen,
        int[] table, nuint tableLen);

    [DllImport(DllName, CallingConvention = CallingConvention.Cdecl)]
    private static extern nuint rust_tienlen_choose_bot_move(
        int[] hand, nuint handLen,
        int[] table, nuint tableLen,
        [Out] int[] outBuf, nuint outCap);

    public static string EngineVersion()
    {
        try
        {
            var ptr = rust_engine_version();
            if (ptr == IntPtr.Zero) return "v3.3-rust";
            try
            {
                return Marshal.PtrToStringUTF8(ptr) ?? "v3.3-rust";
            }
            finally
            {
                rust_free_string(ptr);
            }
        }
        catch
        {
            return "v3.3-rust (fallback)";
        }
    }

    public static bool VerifyTotp(string secret, string code)
    {
        try
        {
            return rust_verify_totp(secret, code);
        }
        catch
        {
            return false;
        }
    }

    public static string SendOtpEmail(string toEmail, string code, string purpose, string recipientName = "")
    {
        try
        {
            var ptr = rust_send_otp_email(toEmail, code, purpose, recipientName);
            if (ptr == IntPtr.Zero) return "";
            try
            {
                return Marshal.PtrToStringUTF8(ptr) ?? "";
            }
            finally
            {
                rust_free_string(ptr);
            }
        }
        catch (Exception ex)
        {
            return ex.Message;
        }
    }

    public static bool TienLenCanBeat(int[] play, int[] table)
    {
        try
        {
            return rust_tienlen_can_beat(play, (nuint)play.Length, table, (nuint)table.Length);
        }
        catch
        {
            return false;
        }
    }

    public static int[] TienLenChooseBotMove(int[] hand, int[] table)
    {
        try
        {
            var buf = new int[13];
            var count = (int)rust_tienlen_choose_bot_move(hand, (nuint)hand.Length, table, (nuint)table.Length, buf, (nuint)buf.Length);
            if (count <= 0) return Array.Empty<int>();
            var res = new int[count];
            Array.Copy(buf, res, count);
            return res;
        }
        catch
        {
            return Array.Empty<int>();
        }
    }
}
