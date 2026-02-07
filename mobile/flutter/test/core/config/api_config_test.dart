import 'package:flutter_test/flutter_test.dart';
import 'package:oolimpica/core/config/api_config.dart';

void main() {
  group('ApiConfig', () {
    test('fromEnvironment creates config with default development values', () {
      final config = ApiConfig.fromEnvironment();
      expect(config.baseUrl, isNotEmpty);
      expect(config.wsUrl, isNotEmpty);
      expect(config.environment, equals(Environment.development));
      expect(config.isDevelopment, isTrue);
      expect(config.isProduction, isFalse);
    });

    test('apiV1Url appends /api/v1 to base URL', () {
      const config = ApiConfig(
        baseUrl: 'https://api.oolimpica.com',
        wsUrl: 'wss://rt.oolimpica.com',
        environment: Environment.production,
      );
      expect(config.apiV1Url, equals('https://api.oolimpica.com/api/v1'));
    });

    test('isDevelopment returns true only for development', () {
      const dev = ApiConfig(
        baseUrl: 'http://localhost',
        wsUrl: 'ws://localhost',
        environment: Environment.development,
      );
      const prod = ApiConfig(
        baseUrl: 'https://api',
        wsUrl: 'wss://rt',
        environment: Environment.production,
      );
      expect(dev.isDevelopment, isTrue);
      expect(prod.isDevelopment, isFalse);
    });

    test('toString includes all fields', () {
      const config = ApiConfig(
        baseUrl: 'https://api.oolimpica.com',
        wsUrl: 'wss://rt',
        environment: Environment.production,
      );
      expect(config.toString(), contains('api.oolimpica.com'));
    });
  });

  group('Environment', () {
    test('fromString parses known values', () {
      expect(Environment.fromString('development'), Environment.development);
      expect(Environment.fromString('staging'), Environment.staging);
      expect(Environment.fromString('production'), Environment.production);
    });

    test('fromString is case-insensitive', () {
      expect(Environment.fromString('PRODUCTION'), Environment.production);
    });

    test('fromString defaults to development', () {
      expect(Environment.fromString('unknown'), Environment.development);
    });
  });
}
