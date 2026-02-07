import 'package:flutter_secure_storage/flutter_secure_storage.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:mocktail/mocktail.dart';
import 'package:oolimpica/core/storage/secure_token_storage.dart';

class MockFlutterSecureStorage extends Mock implements FlutterSecureStorage {}

void main() {
  late MockFlutterSecureStorage mockStorage;
  late SecureTokenStorage tokenStorage;

  setUp(() {
    mockStorage = MockFlutterSecureStorage();
    tokenStorage = SecureTokenStorage(storage: mockStorage);
  });

  group('SecureTokenStorage', () {
    test('readAccessToken returns stored value', () async {
      when(() => mockStorage.read(key: 'oolimpica_access_token'))
          .thenAnswer((_) async => 'test_token');
      final result = await tokenStorage.readAccessToken();
      expect(result, equals('test_token'));
    });

    test('readAccessToken returns null when empty', () async {
      when(() => mockStorage.read(key: 'oolimpica_access_token'))
          .thenAnswer((_) async => null);
      expect(await tokenStorage.readAccessToken(), isNull);
    });

    test('writeTokens stores both tokens', () async {
      when(
        () => mockStorage.write(
          key: any(named: 'key'),
          value: any(named: 'value'),
        ),
      ).thenAnswer((_) async {});
      await tokenStorage.writeTokens(accessToken: 'a', refreshToken: 'r');
      verify(
        () => mockStorage.write(
          key: 'oolimpica_access_token',
          value: 'a',
        ),
      ).called(1);
      verify(
        () => mockStorage.write(
          key: 'oolimpica_refresh_token',
          value: 'r',
        ),
      ).called(1);
    });

    test('deleteAll removes both tokens', () async {
      when(() => mockStorage.delete(key: any(named: 'key')))
          .thenAnswer((_) async {});
      await tokenStorage.deleteAll();
      verify(() => mockStorage.delete(key: 'oolimpica_access_token'))
          .called(1);
      verify(() => mockStorage.delete(key: 'oolimpica_refresh_token'))
          .called(1);
    });

    test('hasToken returns true when exists', () async {
      when(() => mockStorage.read(key: 'oolimpica_access_token'))
          .thenAnswer((_) async => 'token');
      expect(await tokenStorage.hasToken(), isTrue);
    });

    test('hasToken returns false when null', () async {
      when(() => mockStorage.read(key: 'oolimpica_access_token'))
          .thenAnswer((_) async => null);
      expect(await tokenStorage.hasToken(), isFalse);
    });

    test('hasToken returns false when empty', () async {
      when(() => mockStorage.read(key: 'oolimpica_access_token'))
          .thenAnswer((_) async => '');
      expect(await tokenStorage.hasToken(), isFalse);
    });
  });
}
