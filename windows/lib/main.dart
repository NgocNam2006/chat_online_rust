import 'package:flutter/material.dart';
import 'services/firebase_store.dart';
import 'screens/auth_screen.dart';
import 'screens/main_scaffold.dart';

// Exact Android Theme.kt colors
const Color kFacebookBlue = Color(0xFF1877F2);
const Color kFacebookBlueDark = Color(0xFF4599FF);
const Color kTealAccent = Color(0xFF14B8A6);
const Color kAmberAccent = Color(0xFFF59E0B);
const Color kDangerRed = Color(0xFFEF4444);
const Color kSoftBg = Color(0xFFF0F2F5);
const Color kDarkSoftBg = Color(0xFF18191A);
const Color kDarkSurfaceCard = Color(0xFF242526);
const Color kDividerLight = Color(0xFFE4E6EB);
const Color kDividerDark = Color(0xFF3A3B3C);

void main() async {
  WidgetsFlutterBinding.ensureInitialized();
  final store = FirebaseStore();
  await store.init();
  runApp(ChatOnlineRustApp(store: store));
}

class ChatOnlineRustApp extends StatelessWidget {
  final FirebaseStore store;
  const ChatOnlineRustApp({super.key, required this.store});

  @override
  Widget build(BuildContext context) {
    return AnimatedBuilder(
      animation: store,
      builder: (context, _) {
        final lightScheme = const ColorScheme.light(
          primary: kFacebookBlue,
          secondary: kTealAccent,
          surface: Colors.white,
          onPrimary: Colors.white,
          onSurface: Color(0xFF050505),
        );
        final darkScheme = const ColorScheme.dark(
          primary: kFacebookBlueDark,
          secondary: kTealAccent,
          surface: kDarkSurfaceCard,
          onPrimary: Colors.white,
          onSurface: Color(0xFFE4E6EB),
        );

        return MaterialApp(
          title: 'Chat Online Rust v3.3',
          debugShowCheckedModeBanner: false,
          themeMode: store.isDarkMode ? ThemeMode.dark : ThemeMode.light,
          theme: ThemeData(
            useMaterial3: true,
            colorScheme: lightScheme,
            scaffoldBackgroundColor: kSoftBg,
            cardColor: Colors.white,
            dividerColor: kDividerLight,
          ),
          darkTheme: ThemeData(
            useMaterial3: true,
            colorScheme: darkScheme,
            scaffoldBackgroundColor: kDarkSoftBg,
            cardColor: kDarkSurfaceCard,
            dividerColor: kDividerDark,
          ),
          home: store.currentUser == null
              ? AuthScreen(store: store)
              : MainScaffold(store: store),
        );
      },
    );
  }
}
