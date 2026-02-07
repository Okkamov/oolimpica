import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:oolimpica/core/auth/auth_state.dart';
import 'package:oolimpica/core/storage/secure_token_storage.dart';
import 'package:oolimpica/features/auth/data/api/auth_api.dart';
import 'package:oolimpica/features/auth/data/models/auth_models.dart';

final authRepositoryProvider = Provider<AuthRepository>((ref) {
  return AuthRepository(
    api: ref.read(authApiProvider),
    tokenStorage: ref.read(secureTokenStorageProvider),
    authNotifier: ref.read(authStatusProvider.notifier),
  );
});

class AuthRepository {
  AuthRepository({
    required AuthApi api,
    required SecureTokenStorage tokenStorage,
    required AuthStatusNotifier authNotifier,
  })  : _api = api,
        _tokenStorage = tokenStorage,
        _authNotifier = authNotifier;

  final AuthApi _api;
  final SecureTokenStorage _tokenStorage;
  final AuthStatusNotifier _authNotifier;

  Future<void> login(String email, String password) async {
    final tokens = await _api.login(
      LoginRequest(email: email, password: password),
    );
    await _tokenStorage.writeTokens(
      accessToken: tokens.accessToken,
      refreshToken: tokens.refreshToken,
    );
    _authNotifier.setAuthenticated();
  }

  Future<void> register(String email, String password) async {
    await _api.register(RegisterRequest(email: email, password: password));
    // Auto-login after registration
    await login(email, password);
  }

  Future<void> logout() async {
    await _authNotifier.logout();
  }

  Future<UserProfile> getProfile() async {
    return _api.getMe();
  }
}
