using ChatOnlineRust.Services;
using Microsoft.UI;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Media;
using Microsoft.UI.Xaml.Media.Imaging;
using System.Diagnostics;
using Windows.ApplicationModel.DataTransfer;

namespace ChatOnlineRust;

public sealed partial class MainWindow : Window
{
    private readonly FirestoreService _db = new();
    private readonly DispatcherTimer _refreshTimer = new();
    private readonly DispatcherTimer _dodenTimer = new();
    private bool _isRegisterMode = false;
    private bool _isDarkMode = false;
    private bool _sidebarOpen = true;
    private string _activeSection = "feed";

    // Do Den state
    private int _dodenCountdown = 20;
    private int[] _dodenDice = new[] { 1, 2, 3 };
    private string _dodenSelectedSide = "TÀI";
    private string? _dodenBetSide = null;
    private double _dodenBetAmount = 0;
    private string _dodenStatus = "Sẵn sàng đặt cược phiên 20 giây!";
    private TextBlock? _dodenCountdownText;
    private TextBlock? _dodenStatusText;

    // Tien Len state
    private List<int> _tlHand = new();
    private HashSet<int> _tlSelected = new();
    private int[] _tlTable = Array.Empty<int>();
    private string _tlLog = "Chưa bắt đầu ván bài (Rust AI Engine sẵn sàng).";

    public MainWindow()
    {
        InitializeComponent();
        EngineSubtitleText.Text = $"Native Microsoft WinUI 3 • {RustCore.EngineVersion()}";

        _isDarkMode = _db.LoadDarkMode();
        ApplyTheme();

        _refreshTimer.Interval = TimeSpan.FromSeconds(8);
        _refreshTimer.Tick += async (_, _) => await RefreshLiveHeaderAsync();
        _refreshTimer.Start();

        _dodenTimer.Interval = TimeSpan.FromSeconds(1);
        _dodenTimer.Tick += async (_, _) => await OnDoDenTickAsync();
        _dodenTimer.Start();

        if (_db.CurrentUser != null)
        {
            ShowMainShell();
        }
    }

    private void ApplyTheme()
    {
        RootGrid.RequestedTheme = _isDarkMode ? ElementTheme.Dark : ElementTheme.Light;
        BtnThemeToggle.Content = _isDarkMode ? "☀️" : "🌙";
    }

    private void BtnThemeToggle_Click(object sender, RoutedEventArgs e)
    {
        _isDarkMode = !_isDarkMode;
        _db.SaveDarkMode(_isDarkMode);
        ApplyTheme();
    }

    private void BtnToggleSidebar_Click(object sender, RoutedEventArgs e)
    {
        _sidebarOpen = !_sidebarOpen;
        SidebarColumn.Width = _sidebarOpen ? new GridLength(230) : new GridLength(0);
        SidebarPanel.Visibility = _sidebarOpen ? Visibility.Visible : Visibility.Collapsed;
    }

    // MARK: - Auth

    private void BtnModeLogin_Click(object sender, RoutedEventArgs e)
    {
        _isRegisterMode = false;
        TxtAuthDisplayName.Visibility = Visibility.Collapsed;
        TxtAuthEmail.Visibility = Visibility.Collapsed;
        BtnAuthSubmit.Content = "Đăng nhập";
        TxtAuthFeedback.Visibility = Visibility.Collapsed;
    }

    private void BtnModeRegister_Click(object sender, RoutedEventArgs e)
    {
        _isRegisterMode = true;
        TxtAuthDisplayName.Visibility = Visibility.Visible;
        TxtAuthEmail.Visibility = Visibility.Visible;
        TxtAuthTotp.Visibility = Visibility.Collapsed;
        BtnAuthSubmit.Content = "Tạo tài khoản mới";
        TxtAuthFeedback.Visibility = Visibility.Collapsed;
    }

    private async void BtnAuthSubmit_Click(object sender, RoutedEventArgs e)
    {
        BtnAuthSubmit.IsEnabled = false;
        TxtAuthFeedback.Visibility = Visibility.Collapsed;
        try
        {
            if (_isRegisterMode)
            {
                var (ok, msg) = await _db.RegisterAsync(TxtAuthUsername.Text, TxtAuthDisplayName.Text, TxtAuthEmail.Text, TxtAuthPassword.Password);
                if (ok) ShowMainShell();
                else ShowAuthError(msg);
            }
            else
            {
                var (ok, msg) = await _db.LoginAsync(TxtAuthUsername.Text, TxtAuthPassword.Password, TxtAuthTotp.Text);
                if (ok) ShowMainShell();
                else if (msg == "REQUIRE_2FA")
                {
                    TxtAuthTotp.Visibility = Visibility.Visible;
                    ShowAuthError("Tài khoản bật bảo mật 2FA. Vui lòng nhập mã 6 số.");
                }
                else ShowAuthError(msg);
            }
        }
        finally
        {
            BtnAuthSubmit.IsEnabled = true;
        }
    }

    private void ShowAuthError(string msg)
    {
        TxtAuthFeedback.Text = msg;
        TxtAuthFeedback.Visibility = Visibility.Visible;
    }

    private async void ShowMainShell()
    {
        AuthContainer.Visibility = Visibility.Collapsed;
        MainContainer.Visibility = Visibility.Visible;
        var user = _db.CurrentUser!;
        TxtSidebarUser.Text = $"{user.DisplayName} (@{user.Username})";
        BtnNavAdmin.Visibility = user.Role == "admin" ? Visibility.Visible : Visibility.Collapsed;
        await RefreshLiveHeaderAsync();
        await RenderSectionAsync("feed");
    }

    private void BtnLogout_Click(object sender, RoutedEventArgs e)
    {
        _db.Logout();
        MainContainer.Visibility = Visibility.Collapsed;
        AuthContainer.Visibility = Visibility.Visible;
        TxtAuthPassword.Password = "";
        TxtAuthTotp.Text = "";
        TxtAuthTotp.Visibility = Visibility.Collapsed;
    }

    private void BtnCloseAnnouncement_Click(object sender, RoutedEventArgs e)
    {
        _db.DismissedAnnouncement = _db.SystemAnnouncement;
        AnnouncementBanner.Visibility = Visibility.Collapsed;
    }

    private async Task RefreshLiveHeaderAsync()
    {
        if (_db.CurrentUser == null) return;
        var bal = await _db.RefreshWalletAsync();
        BtnWalletChip.Content = $"🪙 {(long)bal:N0} Coin";

        var ann = await _db.FetchSystemAnnouncementAsync();
        if (!string.IsNullOrWhiteSpace(ann) && ann != _db.DismissedAnnouncement)
        {
            TxtAnnouncement.Text = $"📢 {ann}";
            AnnouncementBanner.Visibility = Visibility.Visible;
        }
        else
        {
            AnnouncementBanner.Visibility = Visibility.Collapsed;
        }
    }

    private async void NavButton_Click(object sender, RoutedEventArgs e)
    {
        if (sender is Button btn && btn.Tag is string tag)
        {
            await RenderSectionAsync(tag);
        }
    }

    private async void BtnCheckUpdate_Click(object sender, RoutedEventArgs e)
    {
        TxtUpdateStatus.Text = "Đang kiểm tra GitHub Releases...";
        var info = await _db.CheckForUpdateAsync();
        if (info.HasUpdate)
        {
            TxtUpdateStatus.Text = $"Có bản mới {info.LatestVersion}! Đang mở trình duyệt tải .exe...";
            OpenUrl(info.DownloadUrl);
        }
        else
        {
            TxtUpdateStatus.Text = $"Bạn đang dùng bản mới nhất ({FirestoreService.CurrentVersion}).";
        }
    }

    private static void OpenUrl(string url)
    {
        try { Process.Start(new ProcessStartInfo(url) { UseShellExecute = true }); } catch { }
    }

    // MARK: - Section Router

    private async Task RenderSectionAsync(string section)
    {
        _activeSection = section;
        ContentHost.Children.Clear();

        switch (section)
        {
            case "feed": await RenderFeedAsync(); break;
            case "chat": await RenderChatAsync(); break;
            case "notifications": await RenderNotificationsAsync(); break;
            case "donate": RenderDonate(); break;
            case "orders": await RenderOrdersAsync(); break;
            case "games": RenderGames(); break;
            case "groups": await RenderGroupsAsync(); break;
            case "fanpages": await RenderFanpagesAsync(); break;
            case "settings": RenderSettings(); break;
            case "admin": await RenderAdminAsync(); break;
        }
    }

    private Border MakeCard(UIElement child) => new()
    {
        CornerRadius = new CornerRadius(12),
        Padding = new Thickness(16),
        Background = (Brush)Application.Current.Resources["CardBackgroundFillColorDefaultBrush"],
        BorderBrush = (Brush)Application.Current.Resources["CardStrokeColorDefaultBrush"],
        BorderThickness = new Thickness(1),
        Child = child
    };

    // MARK: - 1. Feed

    private async Task RenderFeedAsync()
    {
        ContentHost.Children.Add(new TextBlock { Text = "🏠 Bảng tin cộng đồng", FontSize = 22, FontWeight = Microsoft.UI.Text.FontWeights.Bold });

        var composerBox = new TextBox { PlaceholderText = "Bạn đang nghĩ gì? Chia sẻ với mọi người...", AcceptsReturn = true, MinHeight = 64 };
        var btnPost = new Button { Content = "Đăng bài viết", Style = (Style)Application.Current.Resources["AccentButtonStyle"], HorizontalAlignment = HorizontalAlignment.Right };
        btnPost.Click += async (_, _) =>
        {
            if (string.IsNullOrWhiteSpace(composerBox.Text)) return;
            await _db.CreatePostAsync(composerBox.Text);
            await RenderSectionAsync("feed");
        };
        var composerStack = new StackPanel { Spacing = 10 };
        composerStack.Children.Add(composerBox);
        composerStack.Children.Add(btnPost);
        ContentHost.Children.Add(MakeCard(composerStack));

        var posts = await _db.GetPostsAsync();
        if (posts.Count == 0)
        {
            ContentHost.Children.Add(new TextBlock { Text = "Chưa có bài viết nào.", Opacity = 0.7 });
            return;
        }

        foreach (var post in posts)
        {
            var stack = new StackPanel { Spacing = 6 };
            var authorLine = post.AuthorVerified ? $"{post.AuthorName} ✓" : post.AuthorName;
            stack.Children.Add(new TextBlock { Text = authorLine, FontWeight = Microsoft.UI.Text.FontWeights.Bold, FontSize = 15 });
            stack.Children.Add(new TextBlock { Text = post.Content, TextWrapping = TextWrapping.Wrap, FontSize = 14 });
            stack.Children.Add(new TextBlock { Text = $"👍 {post.Likes.Count} lượt thích", FontSize = 12, Opacity = 0.7 });
            ContentHost.Children.Add(MakeCard(stack));
        }
    }

    // MARK: - 2. Global Chat

    private async Task RenderChatAsync()
    {
        ContentHost.Children.Add(new TextBlock { Text = "💬 Phòng Chat Chung (Real-time Sync)", FontSize = 22, FontWeight = Microsoft.UI.Text.FontWeights.Bold });

        var msgs = await _db.GetGlobalChatAsync();
        var msgStack = new StackPanel { Spacing = 8 };
        foreach (var m in msgs.TakeLast(30))
        {
            var isMine = m.SenderId == _db.CurrentUser?.Id;
            var bubble = new Border
            {
                CornerRadius = new CornerRadius(10),
                Padding = new Thickness(12, 8, 12, 8),
                HorizontalAlignment = isMine ? HorizontalAlignment.Right : HorizontalAlignment.Left,
                Background = isMine ? new SolidColorBrush(ColorHelper.FromArgb(255, 24, 119, 242)) : (Brush)Application.Current.Resources["SubtleFillColorSecondaryBrush"],
                Child = new StackPanel
                {
                    Children =
                    {
                        new TextBlock { Text = m.SenderName, FontSize = 11, FontWeight = Microsoft.UI.Text.FontWeights.Bold, Foreground = isMine ? new SolidColorBrush(Colors.White) : null },
                        new TextBlock { Text = m.Text, TextWrapping = TextWrapping.Wrap, Foreground = isMine ? new SolidColorBrush(Colors.White) : null }
                    }
                }
            };
            msgStack.Children.Add(bubble);
        }
        ContentHost.Children.Add(MakeCard(msgStack));

        var inputGrid = new Grid { ColumnSpacing = 8 };
        inputGrid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        inputGrid.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        var txtMsg = new TextBox { PlaceholderText = "Nhập tin nhắn..." };
        var btnSend = new Button { Content = "Gửi", Style = (Style)Application.Current.Resources["AccentButtonStyle"] };
        btnSend.Click += async (_, _) =>
        {
            if (string.IsNullOrWhiteSpace(txtMsg.Text)) return;
            await _db.SendGlobalChatAsync(txtMsg.Text);
            await RenderSectionAsync("chat");
        };
        Grid.SetColumn(txtMsg, 0);
        Grid.SetColumn(btnSend, 1);
        inputGrid.Children.Add(txtMsg);
        inputGrid.Children.Add(btnSend);
        ContentHost.Children.Add(inputGrid);
    }

    // MARK: - 3. Notifications

    private async Task RenderNotificationsAsync()
    {
        ContentHost.Children.Add(new TextBlock { Text = "🔔 Thông báo & Biến động số dư", FontSize = 22, FontWeight = Microsoft.UI.Text.FontWeights.Bold });
        if (!string.IsNullOrWhiteSpace(_db.SystemAnnouncement))
        {
            ContentHost.Children.Add(MakeCard(new TextBlock { Text = $"📢 Quản trị viên: {_db.SystemAnnouncement}", TextWrapping = TextWrapping.Wrap }));
        }
        var txs = await _db.GetTransactionsAsync();
        foreach (var tx in txs.Take(20))
        {
            var sign = tx.Amount >= 0 ? "+" : "";
            ContentHost.Children.Add(MakeCard(new TextBlock
            {
                Text = $"{tx.Description}   ({sign}{(long)tx.Amount:N0} Coin)",
                TextWrapping = TextWrapping.Wrap
            }));
        }
    }

    // MARK: - 4. Donate (VietQR ONLY — NO Transfer Button on Windows!)

    private void RenderDonate()
    {
        ContentHost.Children.Add(new TextBlock { Text = "❤️ Ủng hộ phát triển Chat Online", FontSize = 22, FontWeight = Microsoft.UI.Text.FontWeights.Bold });
        var stack = new StackPanel { Spacing = 12 };
        stack.Children.Add(new TextBlock { Text = "Quét mã VietQR bên dưới bằng ứng dụng ngân hàng trên điện thoại của bạn.", TextWrapping = TextWrapping.Wrap });

        var qrUrl = $"https://img.vietqr.io/image/{FirestoreService.DonateBankId}-{FirestoreService.DonateAccountNo}-compact2.png?amount=50000&addInfo=Ung%20ho%20Chat%20Online&accountName={Uri.EscapeDataString(FirestoreService.DonateAccountName)}";
        var img = new Image { Source = new BitmapImage(new Uri(qrUrl)), MaxWidth = 280, HorizontalAlignment = HorizontalAlignment.Left };
        stack.Children.Add(img);
        stack.Children.Add(new TextBlock { Text = $"Ngân hàng: Vietcombank (VCB)", FontWeight = Microsoft.UI.Text.FontWeights.SemiBold });
        stack.Children.Add(new TextBlock { Text = $"Số tài khoản: {FirestoreService.DonateAccountNo}" });
        stack.Children.Add(new TextBlock { Text = $"Chủ tài khoản: {FirestoreService.DonateAccountName}" });

        var btnCopy = new Button { Content = "📋 Sao chép số tài khoản" };
        btnCopy.Click += (_, _) =>
        {
            var dp = new DataPackage();
            dp.SetText(FirestoreService.DonateAccountNo);
            Clipboard.SetContent(dp);
            btnCopy.Content = "✅ Đã sao chép STK!";
        };
        stack.Children.Add(btnCopy);
        ContentHost.Children.Add(MakeCard(stack));
    }

    // MARK: - 5. Orders & Payments (Coin Transfer + Mandatory Warning + History)

    private async Task RenderOrdersAsync()
    {
        ContentHost.Children.Add(new TextBlock { Text = "💳 Đơn hàng & Thanh toán (Coin)", FontSize = 22, FontWeight = Microsoft.UI.Text.FontWeights.Bold });

        // Mandatory Virtual Currency Warning
        ContentHost.Children.Add(new Border
        {
            CornerRadius = new CornerRadius(10),
            Padding = new Thickness(12),
            Background = new SolidColorBrush(ColorHelper.FromArgb(40, 245, 158, 11)),
            Child = new TextBlock
            {
                Text = "⚠️ Cảnh báo: đây là tiền ảo không liên quan đến tiền thật, nếu mất tiền chúng tôi không chịu trách nhiệm",
                TextWrapping = TextWrapping.Wrap,
                FontWeight = Microsoft.UI.Text.FontWeights.SemiBold
            }
        });

        await _db.RefreshWalletAsync();
        var stack = new StackPanel { Spacing = 10 };
        stack.Children.Add(new TextBlock { Text = $"Số dư hiện tại: {(long)_db.WalletBalance:N0} Coin", FontSize = 20, FontWeight = Microsoft.UI.Text.FontWeights.Bold, Foreground = new SolidColorBrush(ColorHelper.FromArgb(255, 234, 88, 12)) });

        var txtTo = new TextBox { Header = "Username người nhận", PlaceholderText = "Nhập username..." };
        var txtAmt = new TextBox { Header = "Số Coin chuyển", PlaceholderText = "10000" };
        var txtNote = new TextBox { Header = "Lời nhắn", PlaceholderText = "Chuyển Coin..." };
        var txtStatus = new TextBlock { TextWrapping = TextWrapping.Wrap };
        var btnSend = new Button { Content = "Chuyển Coin ngay", Style = (Style)Application.Current.Resources["AccentButtonStyle"] };
        btnSend.Click += async (_, _) =>
        {
            if (!double.TryParse(txtAmt.Text, out var amt)) { txtStatus.Text = "Số Coin không hợp lệ."; return; }
            var (ok, msg) = await _db.TransferCoinAsync(txtTo.Text, amt, txtNote.Text);
            txtStatus.Text = msg;
            if (ok) await RefreshLiveHeaderAsync();
        };
        stack.Children.Add(txtTo);
        stack.Children.Add(txtAmt);
        stack.Children.Add(txtNote);
        stack.Children.Add(btnSend);
        stack.Children.Add(txtStatus);
        ContentHost.Children.Add(MakeCard(stack));

        var txs = await _db.GetTransactionsAsync();
        var histStack = new StackPanel { Spacing = 6 };
        histStack.Children.Add(new TextBlock { Text = "Lịch sử giao dịch Coin", FontWeight = Microsoft.UI.Text.FontWeights.Bold, FontSize = 16 });
        foreach (var tx in txs.Take(20))
        {
            var sign = tx.Amount >= 0 ? "+" : "";
            histStack.Children.Add(new TextBlock { Text = $"• {tx.Description}: {sign}{(long)tx.Amount:N0} Coin", TextWrapping = TextWrapping.Wrap });
        }
        ContentHost.Children.Add(MakeCard(histStack));
    }

    // MARK: - 6. Games Hub (Đỏ Đen 20s + Tiến Lên Miền Nam Rust AI)

    private void RenderGames()
    {
        ContentHost.Children.Add(new TextBlock { Text = "🎮 Trung tâm Trò chơi (Rust Core AI)", FontSize = 22, FontWeight = Microsoft.UI.Text.FontWeights.Bold });

        // Đỏ Đen 20s Card
        var ddStack = new StackPanel { Spacing = 10 };
        _dodenCountdownText = new TextBlock { Text = $"🎲 ĐỎ ĐEN (Tài Xỉu 20s) — Đếm ngược: {_dodenCountdown}s | Xúc xắc: [{string.Join(", ", _dodenDice)}]", FontSize = 16, FontWeight = Microsoft.UI.Text.FontWeights.Bold };
        _dodenStatusText = new TextBlock { Text = _dodenStatus, TextWrapping = TextWrapping.Wrap };
        var txtBet = new TextBox { Header = "Số Coin cược", Text = "10000" };
        var sidePanel = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        var btnTai = new Button { Content = "Đặt TÀI (11-18)" };
        var btnXiu = new Button { Content = "Đặt XỈU (3-10)" };
        var btnAllIn = new Button { Content = "ALL IN" };
        btnTai.Click += async (_, _) => await PlaceDoDenBetAsync("TÀI", txtBet.Text);
        btnXiu.Click += async (_, _) => await PlaceDoDenBetAsync("XỈU", txtBet.Text);
        btnAllIn.Click += (_, _) => txtBet.Text = ((long)Math.Max(0, _db.WalletBalance)).ToString();
        sidePanel.Children.Add(btnTai);
        sidePanel.Children.Add(btnXiu);
        sidePanel.Children.Add(btnAllIn);

        ddStack.Children.Add(_dodenCountdownText);
        ddStack.Children.Add(_dodenStatusText);
        ddStack.Children.Add(txtBet);
        ddStack.Children.Add(sidePanel);
        ContentHost.Children.Add(MakeCard(ddStack));

        // Tiến Lên Miền Nam (Rust AI) Card
        var tlStack = new StackPanel { Spacing = 10 };
        tlStack.Children.Add(new TextBlock { Text = "🃏 Tiến Lên Miền Nam (Rust Bot AI • Chia thưởng 4 hạng: +70% / +30% / -50% / -100%)", FontSize = 16, FontWeight = Microsoft.UI.Text.FontWeights.Bold, TextWrapping = TextWrapping.Wrap });
        var tlStatus = new TextBlock { Text = _tlLog, TextWrapping = TextWrapping.Wrap };
        var tlTableTxt = new TextBlock { Text = _tlTable.Length == 0 ? "Bài trên bàn: Trống" : $"Bài trên bàn: {string.Join(" ", _tlTable.Select(CardLabel))}", FontWeight = Microsoft.UI.Text.FontWeights.SemiBold };

        var btnNewGame = new Button { Content = "Chia bài ván mới (Cược 10,000 Coin)", Style = (Style)Application.Current.Resources["AccentButtonStyle"] };
        btnNewGame.Click += (_, _) =>
        {
            var rng = new Random();
            _tlHand = Enumerable.Range(0, 52).OrderBy(_ => rng.Next()).Take(13).OrderBy(x => x).ToList();
            _tlSelected.Clear();
            _tlTable = Array.Empty<int>();
            _tlLog = "Đã chia 13 lá! Chọn bài rồi bấm Đánh bài.";
            RenderGamesSectionRefresh();
        };

        tlStack.Children.Add(tlStatus);
        tlStack.Children.Add(tlTableTxt);
        tlStack.Children.Add(btnNewGame);

        if (_tlHand.Count > 0)
        {
            var cardsWrap = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 6 };
            foreach (var c in _tlHand)
            {
                var cardVal = c;
                var picked = _tlSelected.Contains(cardVal);
                var b = new Button
                {
                    Content = CardLabel(cardVal),
                    Background = picked ? new SolidColorBrush(ColorHelper.FromArgb(255, 24, 119, 242)) : null,
                    Foreground = picked ? new SolidColorBrush(Colors.White) : null
                };
                b.Click += (_, _) =>
                {
                    if (_tlSelected.Contains(cardVal)) _tlSelected.Remove(cardVal);
                    else _tlSelected.Add(cardVal);
                    RenderGamesSectionRefresh();
                };
                cardsWrap.Children.Add(b);
            }
            tlStack.Children.Add(new ScrollViewer { HorizontalScrollBarVisibility = ScrollBarVisibility.Auto, Content = cardsWrap });

            var actPanel = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
            var btnPlay = new Button { Content = "Đánh bài", Style = (Style)Application.Current.Resources["AccentButtonStyle"] };
            var btnPass = new Button { Content = "Bỏ lượt" };
            btnPlay.Click += async (_, _) =>
            {
                var play = _tlSelected.OrderBy(x => x).ToArray();
                if (play.Length == 0) return;
                if (!RustCore.TienLenCanBeat(play, _tlTable))
                {
                    _tlLog = "❌ Bộ bài không hợp lệ hoặc không chặn được bài trên bàn!";
                    RenderGamesSectionRefresh();
                    return;
                }
                _tlHand.RemoveAll(c => _tlSelected.Contains(c));
                _tlSelected.Clear();
                _tlTable = play;
                if (_tlHand.Count == 0)
                {
                    await _db.AdjustBalanceAsync(28000, "Về Nhất Tiến Lên Miền Nam (+70% pot)", "tienlen_win");
                    await RefreshLiveHeaderAsync();
                    _tlLog = "🏆 Bạn về Nhất! Nhận +28,000 Coin!";
                    RenderGamesSectionRefresh();
                    return;
                }
                var botHand = Enumerable.Range(0, 52).Where(x => !_tlHand.Contains(x) && !_tlTable.Contains(x)).Take(8).ToArray();
                var botMove = RustCore.TienLenChooseBotMove(botHand, _tlTable);
                if (botMove.Length == 0)
                {
                    _tlTable = Array.Empty<int>();
                    _tlLog = "🤖 Bot bỏ lượt! Bạn đánh tự do.";
                }
                else
                {
                    _tlTable = botMove;
                    _tlLog = $"🤖 Bot đánh: {string.Join(" ", botMove.Select(CardLabel))}";
                }
                RenderGamesSectionRefresh();
            };
            btnPass.Click += (_, _) =>
            {
                _tlTable = Array.Empty<int>();
                _tlSelected.Clear();
                _tlLog = "Bạn bỏ lượt. Vòng mới bắt đầu!";
                RenderGamesSectionRefresh();
            };
            actPanel.Children.Add(btnPlay);
            actPanel.Children.Add(btnPass);
            tlStack.Children.Add(actPanel);
        }

        ContentHost.Children.Add(MakeCard(tlStack));
    }

    private void RenderGamesSectionRefresh()
    {
        if (_activeSection == "games")
        {
            ContentHost.Children.Clear();
            RenderGames();
        }
    }

    private async Task PlaceDoDenBetAsync(string side, string amountText)
    {
        if (!double.TryParse(amountText, out var amt) || amt <= 0 || amt > _db.WalletBalance)
        {
            _dodenStatus = "❌ Số Coin không hợp lệ hoặc vượt số dư!";
            if (_dodenStatusText != null) _dodenStatusText.Text = _dodenStatus;
            return;
        }
        _dodenSelectedSide = side;
        _dodenBetSide = side;
        _dodenBetAmount = amt;
        await _db.AdjustBalanceAsync(-amt, $"Cược Đỏ Đen ({side})", "doden_bet");
        await RefreshLiveHeaderAsync();
        _dodenStatus = $"✅ Đã đặt {(long)amt:N0} Coin vào {side}. Chờ hết giờ...";
        if (_dodenStatusText != null) _dodenStatusText.Text = _dodenStatus;
    }

    private async Task OnDoDenTickAsync()
    {
        if (_db.CurrentUser == null) return;
        if (_dodenCountdown > 1)
        {
            _dodenCountdown--;
        }
        else
        {
            var rng = new Random();
            _dodenDice = new[] { rng.Next(1, 7), rng.Next(1, 7), rng.Next(1, 7) };
            var sum = _dodenDice.Sum();
            var outcome = sum >= 11 ? "TÀI" : "XỈU";
            if (_dodenBetSide != null && _dodenBetAmount > 0)
            {
                if (_dodenBetSide == outcome)
                {
                    var win = _dodenBetAmount * 2;
                    await _db.AdjustBalanceAsync(win, $"Thắng Đỏ Đen ({outcome})", "doden_win");
                    await RefreshLiveHeaderAsync();
                    _dodenStatus = $"🎉 THẮNG +{(long)win:N0} Coin! (Kết quả: {outcome} - {sum})";
                }
                else
                {
                    _dodenStatus = $"😢 Thua {(long)_dodenBetAmount:N0} Coin (Ra {outcome} - {sum})";
                }
                _dodenBetSide = null;
                _dodenBetAmount = 0;
            }
            _dodenCountdown = 20;
        }

        if (_activeSection == "games" && _dodenCountdownText != null)
        {
            _dodenCountdownText.Text = $"🎲 ĐỎ ĐEN (Tài Xỉu 20s) — Đếm ngược: {_dodenCountdown}s | Xúc xắc: [{string.Join(", ", _dodenDice)}]";
            if (_dodenStatusText != null) _dodenStatusText.Text = _dodenStatus;
        }
    }

    private static string CardLabel(int id)
    {
        string[] ranks = { "3", "4", "5", "6", "7", "8", "9", "10", "J", "Q", "K", "A", "2" };
        string[] suits = { "♠", "♣", "♦", "♥" };
        return $"{ranks[Math.Clamp(id / 4, 0, 12)]}{suits[Math.Clamp(id % 4, 0, 3)]}";
    }

    // MARK: - 7. Groups, Fanpages, Settings, Admin

    private async Task RenderGroupsAsync()
    {
        ContentHost.Children.Add(new TextBlock { Text = "👥 Hội nhóm cộng đồng", FontSize = 22, FontWeight = Microsoft.UI.Text.FontWeights.Bold });
        var txtName = new TextBox { PlaceholderText = "Tên hội nhóm mới..." };
        var txtDesc = new TextBox { PlaceholderText = "Mô tả ngắn..." };
        var btnCreate = new Button { Content = "Tạo hội nhóm", Style = (Style)Application.Current.Resources["AccentButtonStyle"] };
        btnCreate.Click += async (_, _) =>
        {
            await _db.CreateGroupAsync(txtName.Text, txtDesc.Text);
            await RenderSectionAsync("groups");
        };
        var createStack = new StackPanel { Spacing = 8 };
        createStack.Children.Add(txtName);
        createStack.Children.Add(txtDesc);
        createStack.Children.Add(btnCreate);
        ContentHost.Children.Add(MakeCard(createStack));

        foreach (var g in await _db.GetGroupsAsync())
        {
            ContentHost.Children.Add(MakeCard(new StackPanel
            {
                Spacing = 4,
                Children =
                {
                    new TextBlock { Text = g.Name, FontWeight = Microsoft.UI.Text.FontWeights.Bold, FontSize = 16 },
                    new TextBlock { Text = $"{g.Members.Count} thành viên • {g.Description}", TextWrapping = TextWrapping.Wrap, Opacity = 0.8 }
                }
            }));
        }
    }

    private async Task RenderFanpagesAsync()
    {
        ContentHost.Children.Add(new TextBlock { Text = "🚩 Fanpages & Quảng cáo", FontSize = 22, FontWeight = Microsoft.UI.Text.FontWeights.Bold });
        foreach (var p in await _db.GetFanpagesAsync())
        {
            ContentHost.Children.Add(MakeCard(new StackPanel
            {
                Spacing = 4,
                Children =
                {
                    new TextBlock { Text = p.Name, FontWeight = Microsoft.UI.Text.FontWeights.Bold, FontSize = 16 },
                    new TextBlock { Text = $"{p.Category} • {p.Followers.Count} theo dõi • {p.Description}", TextWrapping = TextWrapping.Wrap, Opacity = 0.8 }
                }
            }));
        }
    }

    private void RenderSettings()
    {
        ContentHost.Children.Add(new TextBlock { Text = "⚙️ Cài đặt & Bảo mật", FontSize = 22, FontWeight = Microsoft.UI.Text.FontWeights.Bold });
        var user = _db.CurrentUser!;
        var stack = new StackPanel { Spacing = 10 };
        stack.Children.Add(new TextBlock { Text = $"Tài khoản: {user.DisplayName} (@{user.Username}) — Role: {user.Role.ToUpperInvariant()}" });
        stack.Children.Add(new TextBlock { Text = $"Phiên bản: {FirestoreService.CurrentVersion} • Engine: {RustCore.EngineVersion()}" });

        var txtSecret = new TextBox { Header = "Kiểm tra mã 2FA (Rust TOTP Engine)", Text = "JBSWY3DPEHPK3PXP" };
        var txtCode = new TextBox { PlaceholderText = "Nhập mã 6 số..." };
        var txtRes = new TextBlock();
        var btnVerify = new Button { Content = "Xác thực TOTP qua Rust DLL" };
        btnVerify.Click += (_, _) =>
        {
            var ok = RustCore.VerifyTotp(txtSecret.Text, txtCode.Text);
            txtRes.Text = ok ? "✅ Mã 2FA hợp lệ (Verified by chat_online_rust.dll)" : "❌ Mã 2FA không chính xác";
        };
        stack.Children.Add(txtSecret);
        stack.Children.Add(txtCode);
        stack.Children.Add(btnVerify);
        stack.Children.Add(txtRes);
        ContentHost.Children.Add(MakeCard(stack));
    }

    private async Task RenderAdminAsync()
    {
        ContentHost.Children.Add(new TextBlock { Text = "🛡️ Bảng điều khiển Quản trị viên", FontSize = 22, FontWeight = Microsoft.UI.Text.FontWeights.Bold });
        var txtAnn = new TextBox { Header = "Thông báo toàn ứng dụng (hỗ trợ xuống dòng)", Text = _db.SystemAnnouncement, AcceptsReturn = true, MinHeight = 72 };
        var btnSave = new Button { Content = "Phát thông báo", Style = (Style)Application.Current.Resources["AccentButtonStyle"] };
        var btnClear = new Button { Content = "Xoá thông báo" };
        btnSave.Click += async (_, _) =>
        {
            await _db.UpdateSystemAnnouncementAsync(txtAnn.Text);
            await RefreshLiveHeaderAsync();
        };
        btnClear.Click += async (_, _) =>
        {
            txtAnn.Text = "";
            await _db.UpdateSystemAnnouncementAsync("");
            await RefreshLiveHeaderAsync();
        };
        var row = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        row.Children.Add(btnSave);
        row.Children.Add(btnClear);
        var stack = new StackPanel { Spacing = 10 };
        stack.Children.Add(txtAnn);
        stack.Children.Add(row);
        ContentHost.Children.Add(MakeCard(stack));
    }
}
