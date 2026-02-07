import 'dart:async';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:oolimpica/core/storage/secure_token_storage.dart';

enum AuthStatus { unknown, authenticated, unauthenticated }

final authStatusProvider =
    AsyncNotifierProvider<AuthStatusNotifier, AuthStatus>(
  AuthStatusNotifier.new,
);

class AuthStatusNotifier extends AsyncNotifier<AuthStatus> {
  @override
  FutureOr<AuthStatus> build() async {
    final storage = ref.read(secureTokenStorageProvider);
    final hasToken = await storage.hasToken();
    return hasToken ? AuthStatus.authenticated : AuthStatus.unauthenticated;
  }

  void setAuthenticated() {
    state = const AsyncData(AuthStatus.authenticated);
  }

  Future<void> logout() async {
    final storage = ref.read(secureTokenStorageProvider);
    await storage.deleteAll();
    state = const AsyncData(AuthStatus.unauthenticated);
  }
}
