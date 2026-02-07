import 'package:flutter_test/flutter_test.dart';
import 'package:mocktail/mocktail.dart';
import 'package:oolimpica/core/auth/auth_state.dart';
import 'package:oolimpica/core/storage/secure_token_storage.dart';
import 'package:oolimpica/features/auth/data/api/auth_api.dart';
import 'package:oolimpica/features/auth/data/models/auth_models.dart';
import 'package:oolimpica/features/auth/data/repositories/auth_repository.dart';

class MockAuthApi extends Mock implements AuthApi {}

class MockSecureTokenStorage extends Mock implements SecureTokenStorage {}

class MockAuthStatusNotifier extends Mock implements AuthStatusNotifier {}

void main() {
  late MockAuthApi mockApi;
  late MockSecureTokenStorage mockStorage;
  late MockAuthStatusNotifier mockNotifier;
  late AuthRepository repository;

  setUp(() {
    mockApi = MockAuthApi();
    mockStorage = MockSecureTokenStorage();
    mockNotifier = MockAuthStatusNotifier();
    repository = AuthRepository(
      api: mockApi,
      tokenStorage: mockStorage,
      authNotifier: mockNotifier,
    );
  });

  setUpAll(() {
    registerFallbackValue(const LoginRequest(email: '', password: ''));
    registerFallbackValue(const RegisterRequest(email: '', password: ''));
  });

  group('AuthRepository', () {
    test('login stores tokens and sets authenticated', () async {
      when(() => mockApi.login(any())).thenAnswer(
        (_) async => const TokenPair(
          accessToken: 'a',
          refreshToken: 'r',
          expiresAt: 123,
        ),
      );
      when(
        () => mockStorage.writeTokens(
          accessToken: any(named: 'accessToken'),
          refreshToken: any(named: 'refreshToken'),
        ),
      ).thenAnswer((_) async {});
      when(() => mockNotifier.setAuthenticated()).thenReturn(null);

      await repository.login('test@test.com', 'pass');

      verify(
        () => mockStorage.writeTokens(
          accessToken: 'a',
          refreshToken: 'r',
        ),
      ).called(1);
      verify(() => mockNotifier.setAuthenticated()).called(1);
    });

    test('register calls register then login', () async {
      when(() => mockApi.register(any()))
          .thenAnswer((_) async => {'user_id': 'u1'});
      when(() => mockApi.login(any())).thenAnswer(
        (_) async => const TokenPair(
          accessToken: 'a',
          refreshToken: 'r',
          expiresAt: 123,
        ),
      );
      when(
        () => mockStorage.writeTokens(
          accessToken: any(named: 'accessToken'),
          refreshToken: any(named: 'refreshToken'),
        ),
      ).thenAnswer((_) async {});
      when(() => mockNotifier.setAuthenticated()).thenReturn(null);

      await repository.register('test@test.com', 'pass');

      verify(() => mockApi.register(any())).called(1);
      verify(() => mockApi.login(any())).called(1);
    });

    test('getProfile returns UserProfile', () async {
      when(() => mockApi.getMe()).thenAnswer(
        (_) async => const UserProfile(id: 'u1', email: 'a@b.com'),
      );

      final profile = await repository.getProfile();
      expect(profile.id, 'u1');
    });
  });
}
