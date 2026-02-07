import 'package:dio/dio.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:oolimpica/core/config/api_config.dart';
import 'package:oolimpica/core/network/interceptors/auth_interceptor.dart';
import 'package:oolimpica/core/network/interceptors/logging_interceptor.dart';

final apiConfigProvider = Provider<ApiConfig>((ref) {
  return ApiConfig.fromEnvironment();
});

final apiClientProvider = Provider<Dio>((ref) {
  final config = ref.watch(apiConfigProvider);
  final dio = Dio(
    BaseOptions(
      baseUrl: config.apiV1Url,
      connectTimeout: const Duration(seconds: 15),
      receiveTimeout: const Duration(seconds: 15),
      sendTimeout: const Duration(seconds: 15),
      headers: {
        'Content-Type': 'application/json',
        'Accept': 'application/json',
      },
    ),
  );
  dio.interceptors.add(ref.read(authInterceptorProvider));
  if (config.isDevelopment && kDebugMode) {
    dio.interceptors.add(const OolimpicaLoggingInterceptor());
  }
  return dio;
});

class ApiException implements Exception {
  const ApiException({
    required this.statusCode,
    required this.message,
    this.data,
  });

  factory ApiException.fromResponse(Response<dynamic> response) {
    final data = response.data;
    var message = 'Unknown error';
    if (data is Map<String, dynamic> && data.containsKey('error')) {
      message = data['error'] as String;
    }
    return ApiException(
      statusCode: response.statusCode ?? 500,
      message: message,
      data: data,
    );
  }

  final int statusCode;
  final String message;
  final dynamic data;

  bool get isUnauthorized => statusCode == 401;
  bool get isNotFound => statusCode == 404;
  bool get isConflict => statusCode == 409;

  @override
  String toString() => 'ApiException($statusCode): $message';
}
