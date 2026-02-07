import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:mocktail/mocktail.dart';
import 'package:oolimpica/core/auth/auth_state.dart';
import 'package:oolimpica/core/storage/secure_token_storage.dart';

class MockSecureTokenStorage extends Mock implements SecureTokenStorage {}

void main() {
  late MockSecureTokenStorage mockStorage;
  late ProviderContainer container;

  setUp(() {
    mockStorage = MockSecureTokenStorage();
  });

  tearDown(() {
    container.dispose();
  });

  ProviderContainer createContainer() {
    return ProviderContainer(
      overrides: [
        secureTokenStorageProvider.overrideWithValue(mockStorage),
      ],
    );
  }

  group('AuthStatusNotifier', () {
    test('initial state is authenticated when token exists', () async {
      when(() => mockStorage.hasToken()).thenAnswer((_) async => true);
      container = createContainer();
      await container.read(authStatusProvider.future);
      expect(
        container.read(authStatusProvider).value,
        AuthStatus.authenticated,
      );
    });

    test('initial state is unauthenticated when no token', () async {
      when(() => mockStorage.hasToken()).thenAnswer((_) async => false);
      container = createContainer();
      await container.read(authStatusProvider.future);
      expect(
        container.read(authStatusProvider).value,
        AuthStatus.unauthenticated,
      );
    });

    test('setAuthenticated transitions state', () async {
      when(() => mockStorage.hasToken()).thenAnswer((_) async => false);
      container = createContainer();
      await container.read(authStatusProvider.future);
      container.read(authStatusProvider.notifier).setAuthenticated();
      expect(
        container.read(authStatusProvider).value,
        AuthStatus.authenticated,
      );
    });

    test('logout clears tokens', () async {
      when(() => mockStorage.hasToken()).thenAnswer((_) async => true);
      when(() => mockStorage.deleteAll()).thenAnswer((_) async {});
      container = createContainer();
      await container.read(authStatusProvider.future);
      await container.read(authStatusProvider.notifier).logout();
      expect(
        container.read(authStatusProvider).value,
        AuthStatus.unauthenticated,
      );
      verify(() => mockStorage.deleteAll()).called(1);
    });
  });
}
