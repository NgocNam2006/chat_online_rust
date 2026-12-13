using System.Net.Http;
using System.Security.Cryptography;
using System.Text;
using System.Text.Json;

namespace ChatOnlineRust.Services;

public class UserModel
{
    public string Id { get; set; } = "";
    public string Username { get; set; } = "";
    public string DisplayName { get; set; } = "";
    public string Email { get; set; } = "";
    public string Role { get; set; } = "user";
    public bool IsVerified { get; set; }
    public bool IsBanned { get; set; }
    public bool TwoFactorEnabled { get; set; }
    public string TwoFactorSecret { get; set; } = "";
}

public class PostModel
{
    public string Id { get; set; } = "";
    public string AuthorId { get; set; } = "";
    public string AuthorName { get; set; } = "";
    public bool AuthorVerified { get; set; }
    public string Content { get; set; } = "";
    public List<string> Likes { get; set; } = new();
    public string CreatedAt { get; set; } = "";
}

public class StoryModel
{
    public string Id { get; set; } = "";
    public string AuthorName { get; set; } = "";
    public string Content { get; set; } = "";
}

public class ChatMessageModel
{
    public string Id { get; set; } = "";
    public string SenderId { get; set; } = "";
    public string SenderName { get; set; } = "";
    public string Text { get; set; } = "";
    public string CreatedAt { get; set; } = "";
}

public class TransactionModel
{
    public string Id { get; set; } = "";
    public string UserId { get; set; } = "";
    public string Type { get; set; } = "";
    public double Amount { get; set; }
    public string Description { get; set; } = "";
    public string CreatedAt { get; set; } = "";
}

public class GroupModel
{
    public string Id { get; set; } = "";
    public string Name { get; set; } = "";
    public string Description { get; set; } = "";
    public List<string> Members { get; set; } = new();
}

public class FanpageModel
{
    public string Id { get; set; } = "";
    public string Name { get; set; } = "";
    public string Category { get; set; } = "";
    public string Description { get; set; } = "";
    public List<string> Followers { get; set; } = new();
}

public class TienLenRoomModel
{
    public string Id { get; set; } = "";
    public string Name { get; set; } = "";
    public string HostName { get; set; } = "";
    public int MaxPlayers { get; set; } = 4;
    public int BotCount { get; set; } = 3;
    public double BetAmount { get; set; } = 10000;
}

public class UpdateInfoModel
{
    public string LatestVersion { get; set; } = "";
    public string DownloadUrl { get; set; } = "";
    public bool HasUpdate { get; set; }
}

public class FirestoreService
{
    public const string CurrentVersion = "v3.3-rust";
    public const string GithubRepo = "NgocNam2006/chat_online_rust";
    public const string DonateBankId = "VCB";
    public const string DonateAccountNo = "1029140846";
    public const string DonateAccountName = "NGUYEN NGOC NAM";

    private readonly HttpClient _http = new();
    private readonly string _projectId;
    private readonly string _apiKey;
    private readonly string _sessionPath;
    private readonly string _themePath;

    public UserModel? CurrentUser { get; private set; }
    public double WalletBalance { get; private set; }
    public string SystemAnnouncement { get; private set; } = "";
    public string DismissedAnnouncement { get; set; } = "";

    public FirestoreService()
    {
        _projectId = App.GetBuildMetadata("FirebaseProjectId", "chat-online-rust-747");
        _apiKey = App.GetBuildMetadata("FirebaseApiKey", "");
        _http.DefaultRequestHeaders.UserAgent.ParseAdd($"ChatOnlineRust-WinUI3/{CurrentVersion}");

        var appDir = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), "ChatOnlineRust");
        Directory.CreateDirectory(appDir);
        _sessionPath = Path.Combine(appDir, "session.json");
        _themePath = Path.Combine(appDir, "theme.txt");
        RestoreSession();
    }

    private string BaseUrl => $"https://firestore.googleapis.com/v1/projects/{_projectId}/databases/(default)/documents";

    private string WithKey(string url) => string.IsNullOrEmpty(_apiKey) ? url : (url.Contains('?') ? $"{url}&key={_apiKey}" : $"{url}?key={_apiKey}");

    public static string Sha256(string input)
    {
        var bytes = SHA256.HashData(Encoding.UTF8.GetBytes(input));
        return Convert.ToHexString(bytes).ToLowerInvariant();
    }

    public bool LoadDarkMode()
    {
        try { return File.Exists(_themePath) && File.ReadAllText(_themePath).Trim() == "dark"; }
        catch { return false; }
    }

    public void SaveDarkMode(bool isDark)
    {
        try { File.WriteAllText(_themePath, isDark ? "dark" : "light"); } catch { }
    }

    private void SaveSession(UserModel user)
    {
        try { File.WriteAllText(_sessionPath, JsonSerializer.Serialize(user)); } catch { }
    }

    private void RestoreSession()
    {
        try
        {
            if (File.Exists(_sessionPath))
            {
                CurrentUser = JsonSerializer.Deserialize<UserModel>(File.ReadAllText(_sessionPath));
            }
        }
        catch { }
    }

    public void Logout()
    {
        CurrentUser = null;
        WalletBalance = 0;
        try { if (File.Exists(_sessionPath)) File.Delete(_sessionPath); } catch { }
    }

    // MARK: - Firestore JSON Helpers

    private static string GetStr(JsonElement fields, string name, string fallback = "")
    {
        if (fields.ValueKind == JsonValueKind.Object && fields.TryGetProperty(name, out var prop))
        {
            if (prop.TryGetProperty("stringValue", out var sv)) return sv.GetString() ?? fallback;
            if (prop.TryGetProperty("timestampValue", out var tv)) return tv.GetString() ?? fallback;
        }
        return fallback;
    }

    private static bool GetBool(JsonElement fields, string name)
    {
        if (fields.ValueKind == JsonValueKind.Object && fields.TryGetProperty(name, out var prop) && prop.TryGetProperty("booleanValue", out var bv))
            return bv.GetBoolean();
        return false;
    }

    private static double GetNum(JsonElement fields, string name)
    {
        if (fields.ValueKind == JsonValueKind.Object && fields.TryGetProperty(name, out var prop))
        {
            if (prop.TryGetProperty("doubleValue", out var dv)) return dv.GetDouble();
            if (prop.TryGetProperty("integerValue", out var iv) && double.TryParse(iv.GetString(), out var d)) return d;
        }
        return 0;
    }

    private static List<string> GetStrArray(JsonElement fields, string name)
    {
        var list = new List<string>();
        if (fields.ValueKind == JsonValueKind.Object && fields.TryGetProperty(name, out var prop)
            && prop.TryGetProperty("arrayValue", out var av)
            && av.TryGetProperty("values", out var vals) && vals.ValueKind == JsonValueKind.Array)
        {
            foreach (var v in vals.EnumerateArray())
            {
                if (v.TryGetProperty("stringValue", out var sv) && sv.GetString() is string s)
                    list.Add(s);
            }
        }
        return list;
    }

    private static string DocId(JsonElement doc)
    {
        if (doc.TryGetProperty("name", out var n) && n.GetString() is string s)
        {
            var idx = s.LastIndexOf('/');
            return idx >= 0 ? s[(idx + 1)..] : s;
        }
        return "";
    }

    // MARK: - Auth

    public async Task<(bool Ok, string Message)> LoginAsync(string username, string password, string totpCode = "")
    {
        var clean = username.Trim();
        if (string.IsNullOrEmpty(clean) || string.IsNullOrEmpty(password))
            return (false, "Vui lòng nhập đầy đủ tên đăng nhập và mật khẩu.");

        var users = await GetAllUsersRawAsync();
        foreach (var (id, fields) in users)
        {
            if (GetStr(fields, "username") == clean)
            {
                var storedHash = GetStr(fields, "passwordHash");
                if (string.IsNullOrEmpty(storedHash)) storedHash = GetStr(fields, "password");
                var inputHash = Sha256(password);
                if (storedHash != inputHash && storedHash != password)
                    return (false, "Mật khẩu không chính xác.");

                var user = ParseUser(id, fields);
                if (user.IsBanned)
                    return (false, "Tài khoản đã bị khóa bởi quản trị viên.");

                if (user.TwoFactorEnabled && !string.IsNullOrEmpty(user.TwoFactorSecret))
                {
                    if (string.IsNullOrWhiteSpace(totpCode))
                        return (false, "REQUIRE_2FA");
                    if (!RustCore.VerifyTotp(user.TwoFactorSecret, totpCode.Trim()))
                        return (false, "Mã 2FA không hợp lệ.");
                }

                CurrentUser = user;
                SaveSession(user);
                await RefreshWalletAsync();
                return (true, "Đăng nhập thành công!");
            }
        }
        return (false, "Tài khoản không tồn tại.");
    }

    public async Task<(bool Ok, string Message)> RegisterAsync(string username, string displayName, string email, string password)
    {
        var clean = username.Trim();
        if (clean.Length < 3 || password.Length < 6)
            return (false, "Tên đăng nhập ≥ 3 ký tự và mật khẩu ≥ 6 ký tự.");

        var users = await GetAllUsersRawAsync();
        if (users.Any(u => GetStr(u.Fields, "username") == clean))
            return (false, "Tên đăng nhập đã tồn tại.");

        var uid = Guid.NewGuid().ToString("N");
        var now = DateTime.UtcNow.ToString("yyyy-MM-ddTHH:mm:ssZ");
        var payload = new
        {
            fields = new Dictionary<string, object>
            {
                ["username"] = new { stringValue = clean },
                ["displayName"] = new { stringValue = string.IsNullOrWhiteSpace(displayName) ? clean : displayName.Trim() },
                ["email"] = new { stringValue = email.Trim() },
                ["passwordHash"] = new { stringValue = Sha256(password) },
                ["role"] = new { stringValue = "user" },
                ["isVerified"] = new { booleanValue = false },
                ["isBanned"] = new { booleanValue = false },
                ["twoFactorEnabled"] = new { booleanValue = false },
                ["twoFactorSecret"] = new { stringValue = "" },
                ["createdAt"] = new { timestampValue = now }
            }
        };

        var resp = await _http.PatchAsync(WithKey($"{BaseUrl}/users/{uid}"),
            new StringContent(JsonSerializer.Serialize(payload), Encoding.UTF8, "application/json"));
        if (!resp.IsSuccessStatusCode)
            return (false, $"Lỗi đăng ký ({resp.StatusCode})");

        await SetWalletBalanceAbsoluteAsync(uid, 100000);
        CurrentUser = new UserModel
        {
            Id = uid,
            Username = clean,
            DisplayName = string.IsNullOrWhiteSpace(displayName) ? clean : displayName.Trim(),
            Email = email.Trim(),
            Role = "user"
        };
        SaveSession(CurrentUser);
        WalletBalance = 100000;
        return (true, "Đăng ký thành công! Tặng 100,000 Coin khởi đầu.");
    }

    // MARK: - Queries

    private async Task<List<(string Id, JsonElement Fields)>> GetAllUsersRawAsync()
    {
        var list = new List<(string, JsonElement)>();
        try
        {
            var resp = await _http.GetAsync(WithKey($"{BaseUrl}/users?pageSize=100"));
            if (!resp.IsSuccessStatusCode) return list;
            using var doc = JsonDocument.Parse(await resp.Content.ReadAsStringAsync());
            if (doc.RootElement.TryGetProperty("documents", out var docs))
            {
                foreach (var d in docs.EnumerateArray())
                {
                    if (d.TryGetProperty("fields", out var f))
                        list.Add((DocId(d), f.Clone()));
                }
            }
        }
        catch { }
        return list;
    }

    public async Task<List<UserModel>> GetAllUsersAsync()
    {
        var raw = await GetAllUsersRawAsync();
        return raw.Select(r => ParseUser(r.Id, r.Fields)).ToList();
    }

    private static UserModel ParseUser(string id, JsonElement f) => new()
    {
        Id = id,
        Username = GetStr(f, "username"),
        DisplayName = GetStr(f, "displayName", GetStr(f, "username", "User")),
        Email = GetStr(f, "email"),
        Role = GetStr(f, "role", "user"),
        IsVerified = GetBool(f, "isVerified"),
        IsBanned = GetBool(f, "isBanned"),
        TwoFactorEnabled = GetBool(f, "twoFactorEnabled"),
        TwoFactorSecret = GetStr(f, "twoFactorSecret")
    };

    public async Task<string> FetchSystemAnnouncementAsync()
    {
        try
        {
            var resp = await _http.GetAsync(WithKey($"{BaseUrl}/system/config"));
            if (!resp.IsSuccessStatusCode) return SystemAnnouncement;
            using var doc = JsonDocument.Parse(await resp.Content.ReadAsStringAsync());
            if (doc.RootElement.TryGetProperty("fields", out var f))
            {
                var msg = GetStr(f, "announcement");
                if (string.IsNullOrEmpty(msg)) msg = GetStr(f, "globalAnnouncement");
                SystemAnnouncement = msg;
            }
        }
        catch { }
        return SystemAnnouncement;
    }

    public async Task UpdateSystemAnnouncementAsync(string text)
    {
        var payload = new
        {
            fields = new Dictionary<string, object>
            {
                ["announcement"] = new { stringValue = text },
                ["updatedAt"] = new { timestampValue = DateTime.UtcNow.ToString("yyyy-MM-ddTHH:mm:ssZ") }
            }
        };
        await _http.PatchAsync(WithKey($"{BaseUrl}/system/config?updateMask.fieldPaths=announcement&updateMask.fieldPaths=updatedAt"),
            new StringContent(JsonSerializer.Serialize(payload), Encoding.UTF8, "application/json"));
        SystemAnnouncement = text;
    }

    public async Task<double> RefreshWalletAsync()
    {
        if (CurrentUser == null) return 0;
        try
        {
            var resp = await _http.GetAsync(WithKey($"{BaseUrl}/user_wallets/{CurrentUser.Id}"));
            if (resp.IsSuccessStatusCode)
            {
                using var doc = JsonDocument.Parse(await resp.Content.ReadAsStringAsync());
                if (doc.RootElement.TryGetProperty("fields", out var f))
                    WalletBalance = GetNum(f, "balance");
            }
        }
        catch { }
        return WalletBalance;
    }

    private async Task SetWalletBalanceAbsoluteAsync(string uid, double newBalance)
    {
        var payload = new
        {
            fields = new Dictionary<string, object>
            {
                ["balance"] = new { doubleValue = newBalance },
                ["updatedAt"] = new { timestampValue = DateTime.UtcNow.ToString("yyyy-MM-ddTHH:mm:ssZ") }
            }
        };
        await _http.PatchAsync(WithKey($"{BaseUrl}/user_wallets/{uid}"),
            new StringContent(JsonSerializer.Serialize(payload), Encoding.UTF8, "application/json"));
    }

    public async Task AdjustBalanceAsync(double delta, string description, string type = "game")
    {
        if (CurrentUser == null) return;
        await RefreshWalletAsync();
        WalletBalance += delta;
        await SetWalletBalanceAbsoluteAsync(CurrentUser.Id, WalletBalance);

        var txPayload = new
        {
            fields = new Dictionary<string, object>
            {
                ["userId"] = new { stringValue = CurrentUser.Id },
                ["type"] = new { stringValue = type },
                ["amount"] = new { doubleValue = delta },
                ["description"] = new { stringValue = description },
                ["createdAt"] = new { timestampValue = DateTime.UtcNow.ToString("yyyy-MM-ddTHH:mm:ssZ") }
            }
        };
        await _http.PostAsync(WithKey($"{BaseUrl}/wallet_transactions"),
            new StringContent(JsonSerializer.Serialize(txPayload), Encoding.UTF8, "application/json"));
    }

    public async Task<(bool Ok, string Msg)> TransferCoinAsync(string toUsername, double amount, string note)
    {
        if (CurrentUser == null) return (false, "Chưa đăng nhập.");
        await RefreshWalletAsync();
        if (amount <= 0 || amount > WalletBalance) return (false, "Số Coin không hợp lệ hoặc vượt quá số dư.");

        var users = await GetAllUsersAsync();
        var target = users.FirstOrDefault(u => u.Username.Equals(toUsername.Trim(), StringComparison.OrdinalIgnoreCase));
        if (target == null) return (false, $"Không tìm thấy người nhận '{toUsername}'.");
        if (target.Id == CurrentUser.Id) return (false, "Không thể tự chuyển Coin cho chính mình.");

        await AdjustBalanceAsync(-amount, $"Chuyển Coin tới {target.Username}: {note}", "transfer_out");

        double targetBal = 0;
        var resp = await _http.GetAsync(WithKey($"{BaseUrl}/user_wallets/{target.Id}"));
        if (resp.IsSuccessStatusCode)
        {
            using var doc = JsonDocument.Parse(await resp.Content.ReadAsStringAsync());
            if (doc.RootElement.TryGetProperty("fields", out var f)) targetBal = GetNum(f, "balance");
        }
        await SetWalletBalanceAbsoluteAsync(target.Id, targetBal + amount);

        var txIn = new
        {
            fields = new Dictionary<string, object>
            {
                ["userId"] = new { stringValue = target.Id },
                ["type"] = new { stringValue = "transfer_in" },
                ["amount"] = new { doubleValue = amount },
                ["description"] = new { stringValue = $"Nhận Coin từ {CurrentUser.Username}: {note}" },
                ["createdAt"] = new { timestampValue = DateTime.UtcNow.ToString("yyyy-MM-ddTHH:mm:ssZ") }
            }
        };
        await _http.PostAsync(WithKey($"{BaseUrl}/wallet_transactions"),
            new StringContent(JsonSerializer.Serialize(txIn), Encoding.UTF8, "application/json"));

        return (true, $"Đã chuyển {(long)amount:N0} Coin tới {target.Username}!");
    }

    public async Task<List<TransactionModel>> GetTransactionsAsync()
    {
        var list = new List<TransactionModel>();
        if (CurrentUser == null) return list;
        try
        {
            var resp = await _http.GetAsync(WithKey($"{BaseUrl}/wallet_transactions?pageSize=100"));
            if (!resp.IsSuccessStatusCode) return list;
            using var doc = JsonDocument.Parse(await resp.Content.ReadAsStringAsync());
            if (doc.RootElement.TryGetProperty("documents", out var docs))
            {
                foreach (var d in docs.EnumerateArray())
                {
                    if (!d.TryGetProperty("fields", out var f)) continue;
                    if (GetStr(f, "userId") != CurrentUser.Id) continue;
                    list.Add(new TransactionModel
                    {
                        Id = DocId(d),
                        UserId = CurrentUser.Id,
                        Type = GetStr(f, "type"),
                        Amount = GetNum(f, "amount"),
                        Description = GetStr(f, "description"),
                        CreatedAt = GetStr(f, "createdAt")
                    });
                }
            }
        }
        catch { }
        return list.OrderByDescending(x => x.CreatedAt).ToList();
    }

    public async Task<List<PostModel>> GetPostsAsync()
    {
        var list = new List<PostModel>();
        try
        {
            var resp = await _http.GetAsync(WithKey($"{BaseUrl}/social_posts?pageSize=50"));
            if (!resp.IsSuccessStatusCode) return list;
            using var doc = JsonDocument.Parse(await resp.Content.ReadAsStringAsync());
            if (doc.RootElement.TryGetProperty("documents", out var docs))
            {
                foreach (var d in docs.EnumerateArray())
                {
                    if (!d.TryGetProperty("fields", out var f)) continue;
                    list.Add(new PostModel
                    {
                        Id = DocId(d),
                        AuthorId = GetStr(f, "authorId"),
                        AuthorName = GetStr(f, "authorName", "Người dùng"),
                        AuthorVerified = GetBool(f, "authorVerified"),
                        Content = GetStr(f, "content"),
                        Likes = GetStrArray(f, "likes"),
                        CreatedAt = GetStr(f, "createdAt")
                    });
                }
            }
        }
        catch { }
        return list.OrderByDescending(p => p.CreatedAt).ToList();
    }

    public async Task CreatePostAsync(string content)
    {
        if (CurrentUser == null || string.IsNullOrWhiteSpace(content)) return;
        var payload = new
        {
            fields = new Dictionary<string, object>
            {
                ["authorId"] = new { stringValue = CurrentUser.Id },
                ["authorName"] = new { stringValue = CurrentUser.DisplayName },
                ["authorVerified"] = new { booleanValue = CurrentUser.IsVerified },
                ["content"] = new { stringValue = content.Trim() },
                ["likes"] = new { arrayValue = new { values = Array.Empty<object>() } },
                ["commentCount"] = new { integerValue = "0" },
                ["createdAt"] = new { timestampValue = DateTime.UtcNow.ToString("yyyy-MM-ddTHH:mm:ssZ") }
            }
        };
        await _http.PostAsync(WithKey($"{BaseUrl}/social_posts"),
            new StringContent(JsonSerializer.Serialize(payload), Encoding.UTF8, "application/json"));
    }

    public async Task<List<ChatMessageModel>> GetGlobalChatAsync()
    {
        var list = new List<ChatMessageModel>();
        try
        {
            var resp = await _http.GetAsync(WithKey($"{BaseUrl}/global_chat?pageSize=80"));
            if (!resp.IsSuccessStatusCode) return list;
            using var doc = JsonDocument.Parse(await resp.Content.ReadAsStringAsync());
            if (doc.RootElement.TryGetProperty("documents", out var docs))
            {
                foreach (var d in docs.EnumerateArray())
                {
                    if (!d.TryGetProperty("fields", out var f)) continue;
                    list.Add(new ChatMessageModel
                    {
                        Id = DocId(d),
                        SenderId = GetStr(f, "senderId"),
                        SenderName = GetStr(f, "senderName", "User"),
                        Text = GetStr(f, "text"),
                        CreatedAt = GetStr(f, "createdAt")
                    });
                }
            }
        }
        catch { }
        return list.OrderBy(m => m.CreatedAt).ToList();
    }

    public async Task SendGlobalChatAsync(string text)
    {
        if (CurrentUser == null || string.IsNullOrWhiteSpace(text)) return;
        var payload = new
        {
            fields = new Dictionary<string, object>
            {
                ["senderId"] = new { stringValue = CurrentUser.Id },
                ["senderName"] = new { stringValue = CurrentUser.DisplayName },
                ["text"] = new { stringValue = text.Trim() },
                ["createdAt"] = new { timestampValue = DateTime.UtcNow.ToString("yyyy-MM-ddTHH:mm:ssZ") }
            }
        };
        await _http.PostAsync(WithKey($"{BaseUrl}/global_chat"),
            new StringContent(JsonSerializer.Serialize(payload), Encoding.UTF8, "application/json"));
    }

    public async Task<List<GroupModel>> GetGroupsAsync()
    {
        var list = new List<GroupModel>();
        try
        {
            var resp = await _http.GetAsync(WithKey($"{BaseUrl}/community_groups?pageSize=50"));
            if (!resp.IsSuccessStatusCode) return list;
            using var doc = JsonDocument.Parse(await resp.Content.ReadAsStringAsync());
            if (doc.RootElement.TryGetProperty("documents", out var docs))
            {
                foreach (var d in docs.EnumerateArray())
                {
                    if (!d.TryGetProperty("fields", out var f)) continue;
                    list.Add(new GroupModel
                    {
                        Id = DocId(d),
                        Name = GetStr(f, "name", "Hội nhóm"),
                        Description = GetStr(f, "description"),
                        Members = GetStrArray(f, "members")
                    });
                }
            }
        }
        catch { }
        return list;
    }

    public async Task CreateGroupAsync(string name, string description)
    {
        if (CurrentUser == null || string.IsNullOrWhiteSpace(name)) return;
        var payload = new
        {
            fields = new Dictionary<string, object>
            {
                ["name"] = new { stringValue = name.Trim() },
                ["description"] = new { stringValue = description.Trim() },
                ["category"] = new { stringValue = "Cộng đồng" },
                ["members"] = new { arrayValue = new { values = new[] { new { stringValue = CurrentUser.Id } } } },
                ["createdBy"] = new { stringValue = CurrentUser.Id },
                ["createdAt"] = new { timestampValue = DateTime.UtcNow.ToString("yyyy-MM-ddTHH:mm:ssZ") }
            }
        };
        await _http.PostAsync(WithKey($"{BaseUrl}/community_groups"),
            new StringContent(JsonSerializer.Serialize(payload), Encoding.UTF8, "application/json"));
    }

    public async Task<List<FanpageModel>> GetFanpagesAsync()
    {
        var list = new List<FanpageModel>();
        try
        {
            var resp = await _http.GetAsync(WithKey($"{BaseUrl}/fanpages?pageSize=50"));
            if (!resp.IsSuccessStatusCode) return list;
            using var doc = JsonDocument.Parse(await resp.Content.ReadAsStringAsync());
            if (doc.RootElement.TryGetProperty("documents", out var docs))
            {
                foreach (var d in docs.EnumerateArray())
                {
                    if (!d.TryGetProperty("fields", out var f)) continue;
                    list.Add(new FanpageModel
                    {
                        Id = DocId(d),
                        Name = GetStr(f, "name", "Fanpage"),
                        Category = GetStr(f, "category", "Giải trí"),
                        Description = GetStr(f, "description"),
                        Followers = GetStrArray(f, "followers")
                    });
                }
            }
        }
        catch { }
        return list;
    }

    public async Task<UpdateInfoModel> CheckForUpdateAsync()
    {
        var fallback = new UpdateInfoModel
        {
            LatestVersion = CurrentVersion,
            DownloadUrl = $"https://github.com/{GithubRepo}/releases/latest",
            HasUpdate = false
        };
        try
        {
            var resp = await _http.GetAsync($"https://api.github.com/repos/{GithubRepo}/releases/latest");
            if (!resp.IsSuccessStatusCode) return fallback;
            using var doc = JsonDocument.Parse(await resp.Content.ReadAsStringAsync());
            var root = doc.RootElement;
            var tag = root.TryGetProperty("tag_name", out var t) ? t.GetString() ?? CurrentVersion : CurrentVersion;
            var dl = root.TryGetProperty("html_url", out var h) ? h.GetString() ?? fallback.DownloadUrl : fallback.DownloadUrl;
            if (root.TryGetProperty("assets", out var assets) && assets.ValueKind == JsonValueKind.Array)
            {
                foreach (var a in assets.EnumerateArray())
                {
                    var name = a.TryGetProperty("name", out var n) ? n.GetString() ?? "" : "";
                    if (name.EndsWith(".exe", StringComparison.OrdinalIgnoreCase) && a.TryGetProperty("browser_download_url", out var u))
                    {
                        dl = u.GetString() ?? dl;
                        break;
                    }
                }
            }
            return new UpdateInfoModel { LatestVersion = tag, DownloadUrl = dl, HasUpdate = tag != CurrentVersion };
        }
        catch
        {
            return fallback;
        }
    }
}
