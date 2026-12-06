import 'dart:convert';
import 'dart:math';
import 'dart:typed_data';

import 'package:flutter_secure_storage/flutter_secure_storage.dart';

/// Token 文件的 AES-256 数据密钥。
///
/// 密钥只存在于 Android Keystore / iOS Keychain（经 flutter_secure_storage），
/// 每次启动读出后通过 FFI 传给 Rust；明文不落磁盘。
class SecureKeyStore {
  static const _storageKey = 'gfs.vault.key.v1';

  const SecureKeyStore();

  Future<Uint8List> loadOrCreate() async {
    const storage = FlutterSecureStorage();
    final existing = await storage.read(key: _storageKey);
    if (existing != null && existing.isNotEmpty) {
      final decoded = base64Decode(existing);
      if (decoded.length == 32) return decoded;
    }
    final key = Uint8List(32);
    final random = Random.secure();
    for (var index = 0; index < key.length; index++) {
      key[index] = random.nextInt(256);
    }
    await storage.write(key: _storageKey, value: base64Encode(key));
    return key;
  }
}
