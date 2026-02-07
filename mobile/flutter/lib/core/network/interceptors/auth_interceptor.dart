import 'dart:async';
import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:oolimpica/core/storage/secure_token_storage.dart';

final authInterceptorProvider = Provider<AuthInterceptor>((ref) {
  return AuthInterceptor(tokenStorage: ref.read(secureTokenStorageProvider));
});

class AuthInterceptor extends Interceptor {
  AuthInterceptor({required SecureTokenStorage tokenStorage})
      : _tokenStorage = tokenStorage;

  final SecureTokenStorage _tokenStorage;
  Completer<String?>? _refreshCompleter;

  @override
  Future<void> onRequest(
    RequestOptions options,
    RequestInterceptorHandler handler,
  ) async {
    if (_isAuthEndpoint(options.path)) return handler.next(options);
    final token = await _tokenStorage.readAccessToken();
    if (token != null) {
      options.headers['Authorization'] = 'Bearer $token';
    }
    handler.next(options);
  }

  @override
  Future<void> onError(
    DioException err,
    ErrorInterceptorHandler handler,
  ) async {
    if (err.response?.statusCode != 401 ||
        _isAuthEndpoint(err.requestOptions.path)) {
      return handler.next(err);
    }
    final newToken = await _attemptRefresh(err.requestOptions);
    if (newToken == null) {
      await _tokenStorage.deleteAll();
      return handler.next(err);
    }
    try {
      final options = err.requestOptions;
      options.headers['Authorization'] = 'Bearer $newToken';
      final response = await Dio().fetch<dynamic>(options);
      handler.resolve(response);
    } on DioException catch (retryError) {
      handler.next(retryError);
    }
  }

  Future<String?> _attemptRefresh(RequestOptions options) async {
    if (_refreshCompleter != null) return _refreshCompleter!.future;
    _refreshCompleter = Completer<String?>();
    try {
      final refreshToken = await _tokenStorage.readRefreshToken();
      if (refreshToken == null) {
        _refreshCompleter!.complete(null);
        return null;
      }
      final dio = Dio(BaseOptions(baseUrl: options.baseUrl));
      final response = await dio.post<Map<String, dynamic>>(
        '/auth/refresh',
        data: {'refresh_token': refreshToken},
      );
      if (response.statusCode == 200 && response.data != null) {
        final newAccess = response.data!['access_token'] as String;
        final newRefresh = response.data!['refresh_token'] as String;
        await _tokenStorage.writeTokens(
          accessToken: newAccess,
          refreshToken: newRefresh,
        );
        _refreshCompleter!.complete(newAccess);
        return newAccess;
      }
      _refreshCompleter!.complete(null);
      return null;
    } on Exception {
      _refreshCompleter!.complete(null);
      return null;
    } finally {
      _refreshCompleter = null;
    }
  }

  bool _isAuthEndpoint(String path) {
    return path.contains('/auth/login') ||
        path.contains('/auth/register') ||
        path.contains('/auth/refresh');
  }
}
