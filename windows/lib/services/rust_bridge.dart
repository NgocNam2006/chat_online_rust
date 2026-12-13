import 'dart:ffi';
import 'dart:io';
import 'package:ffi/ffi.dart';

typedef _VersionNative = Pointer<Utf8> Function();
typedef _VersionDart = Pointer<Utf8> Function();

typedef _FreeNative = Void Function(Pointer<Utf8>);
typedef _FreeDart = void Function(Pointer<Utf8>);

typedef _VerifyTotpNative = Bool Function(Pointer<Utf8>, Pointer<Utf8>);
typedef _VerifyTotpDart = bool Function(Pointer<Utf8>, Pointer<Utf8>);

typedef _SendOtpNative = Pointer<Utf8> Function(
  Pointer<Utf8>,
  Pointer<Utf8>,
  Pointer<Utf8>,
  Pointer<Utf8>,
);
typedef _SendOtpDart = Pointer<Utf8> Function(
  Pointer<Utf8>,
  Pointer<Utf8>,
  Pointer<Utf8>,
  Pointer<Utf8>,
);

typedef _CanBeatNative = Bool Function(
  Pointer<Int32>,
  IntPtr,
  Pointer<Int32>,
  IntPtr,
);
typedef _CanBeatDart = bool Function(
  Pointer<Int32>,
  int,
  Pointer<Int32>,
  int,
);

typedef _BotMoveNative = IntPtr Function(
  Pointer<Int32>,
  IntPtr,
  Pointer<Int32>,
  IntPtr,
  Pointer<Int32>,
  IntPtr,
);
typedef _BotMoveDart = int Function(
  Pointer<Int32>,
  int,
  Pointer<Int32>,
  int,
  Pointer<Int32>,
  int,
);

class RustBridge {
  static DynamicLibrary? _lib;
  static bool _attempted = false;

  static DynamicLibrary? _open() {
    if (_attempted) return _lib;
    _attempted = true;
    try {
      if (Platform.isWindows) {
        _lib = DynamicLibrary.open('chat_online_rust.dll');
      }
    } catch (_) {
      _lib = null;
    }
    return _lib;
  }

  static String engineVersion() {
    final lib = _open();
    if (lib == null) return 'v3.3-rust';
    try {
      final fn = lib.lookupFunction<_VersionNative, _VersionDart>('rust_engine_version');
      final freeFn = lib.lookupFunction<_FreeNative, _FreeDart>('rust_free_string');
      final ptr = fn();
      if (ptr == nullptr) return 'v3.3-rust';
      final res = ptr.toDartString();
      freeFn(ptr);
      return res;
    } catch (_) {
      return 'v3.3-rust';
    }
  }

  static bool verifyTotp(String secret, String code) {
    final lib = _open();
    if (lib == null) return false;
    final sPtr = secret.toNativeUtf8();
    final cPtr = code.toNativeUtf8();
    try {
      final fn = lib.lookupFunction<_VerifyTotpNative, _VerifyTotpDart>('rust_verify_totp');
      return fn(sPtr, cPtr);
    } catch (_) {
      return false;
    } finally {
      calloc.free(sPtr);
      calloc.free(cPtr);
    }
  }

  static String sendOtpEmail(String toEmail, String code, String purpose, [String recipientName = '']) {
    final lib = _open();
    if (lib == null) return 'Rust DLL not loaded';
    final toPtr = toEmail.toNativeUtf8();
    final codePtr = code.toNativeUtf8();
    final pPtr = purpose.toNativeUtf8();
    final rPtr = recipientName.toNativeUtf8();
    try {
      final fn = lib.lookupFunction<_SendOtpNative, _SendOtpDart>('rust_send_otp_email');
      final freeFn = lib.lookupFunction<_FreeNative, _FreeDart>('rust_free_string');
      final ptr = fn(toPtr, codePtr, pPtr, rPtr);
      if (ptr == nullptr) return '';
      final err = ptr.toDartString();
      freeFn(ptr);
      return err;
    } catch (e) {
      return e.toString();
    } finally {
      calloc.free(toPtr);
      calloc.free(codePtr);
      calloc.free(pPtr);
      calloc.free(rPtr);
    }
  }

  static bool tienLenCanBeat(List<int> play, List<int> table) {
    final lib = _open();
    if (lib == null) return play.isNotEmpty;
    final pBuf = calloc<Int32>(play.isEmpty ? 1 : play.length);
    final tBuf = calloc<Int32>(table.isEmpty ? 1 : table.length);
    for (int i = 0; i < play.length; i++) {
      pBuf[i] = play[i];
    }
    for (int i = 0; i < table.length; i++) {
      tBuf[i] = table[i];
    }
    try {
      final fn = lib.lookupFunction<_CanBeatNative, _CanBeatDart>('rust_tienlen_can_beat');
      return fn(pBuf, play.length, tBuf, table.length);
    } catch (_) {
      return false;
    } finally {
      calloc.free(pBuf);
      calloc.free(tBuf);
    }
  }

  static List<int> tienLenChooseBotMove(List<int> hand, List<int> table) {
    final lib = _open();
    if (lib == null) return const [];
    final hBuf = calloc<Int32>(hand.isEmpty ? 1 : hand.length);
    final tBuf = calloc<Int32>(table.isEmpty ? 1 : table.length);
    final outBuf = calloc<Int32>(13);
    for (int i = 0; i < hand.length; i++) {
      hBuf[i] = hand[i];
    }
    for (int i = 0; i < table.length; i++) {
      tBuf[i] = table[i];
    }
    try {
      final fn = lib.lookupFunction<_BotMoveNative, _BotMoveDart>('rust_tienlen_choose_bot_move');
      final count = fn(hBuf, hand.length, tBuf, table.length, outBuf, 13);
      return List<int>.generate(count < 0 ? 0 : count, (i) => outBuf[i]);
    } catch (_) {
      return const [];
    } finally {
      calloc.free(hBuf);
      calloc.free(tBuf);
      calloc.free(outBuf);
    }
  }
}
