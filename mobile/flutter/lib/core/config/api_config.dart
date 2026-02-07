import 'package:flutter/foundation.dart';

@immutable
class ApiConfig {
  const ApiConfig({
    required this.baseUrl,
    required this.wsUrl,
    required this.environment,
  });

  factory ApiConfig.fromEnvironment() {
    const baseUrl = String.fromEnvironment(
      'API_BASE_URL',
      defaultValue: 'http://10.0.2.2:3000',
    );
    const wsUrl = String.fromEnvironment(
      'WS_BASE_URL',
      defaultValue: 'ws://10.0.2.2:3001',
    );
    const env = String.fromEnvironment(
      'ENV',
      defaultValue: 'development',
    );
    return ApiConfig(
      baseUrl: baseUrl,
      wsUrl: wsUrl,
      environment: Environment.fromString(env),
    );
  }

  final String baseUrl;
  final String wsUrl;
  final Environment environment;

  String get apiV1Url => '$baseUrl/api/v1';
  bool get isDevelopment => environment == Environment.development;
  bool get isProduction => environment == Environment.production;

  @override
  String toString() =>
      'ApiConfig(baseUrl: $baseUrl, wsUrl: $wsUrl, env: $environment)';
}

enum Environment {
  development,
  staging,
  production;

  static Environment fromString(String value) {
    return Environment.values.firstWhere(
      (e) => e.name == value.toLowerCase(),
      orElse: () => Environment.development,
    );
  }
}
