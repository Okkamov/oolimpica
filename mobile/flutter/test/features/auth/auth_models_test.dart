import 'package:flutter_test/flutter_test.dart';
import 'package:oolimpica/features/auth/data/models/auth_models.dart';

void main() {
  group('LoginRequest', () {
    test('toJson and fromJson roundtrip', () {
      const request =
          LoginRequest(email: 'test@test.com', password: 'pass123');
      final json = request.toJson();
      final restored = LoginRequest.fromJson(json);
      expect(restored.email, 'test@test.com');
      expect(restored.password, 'pass123');
    });
  });

  group('RegisterRequest', () {
    test('toJson and fromJson roundtrip', () {
      const request =
          RegisterRequest(email: 'test@test.com', password: 'pass123');
      final json = request.toJson();
      final restored = RegisterRequest.fromJson(json);
      expect(restored.email, 'test@test.com');
    });
  });

  group('TokenPair', () {
    test('fromJson parses snake_case keys', () {
      final json = {
        'access_token': 'abc',
        'refresh_token': 'def',
        'expires_at': 1234567890,
      };
      final pair = TokenPair.fromJson(json);
      expect(pair.accessToken, 'abc');
      expect(pair.refreshToken, 'def');
      expect(pair.expiresAt, 1234567890);
    });
  });

  group('AuthUser', () {
    test('fromJson parses correctly', () {
      final json = {'id': 'u1', 'email': 'a@b.com', 'displayName': 'Test'};
      final user = AuthUser.fromJson(json);
      expect(user.id, 'u1');
      expect(user.email, 'a@b.com');
    });
  });

  group('UserProfile', () {
    test('fromJson handles all fields', () {
      final json = {
        'id': 'u1',
        'email': 'a@b.com',
        'displayName': 'Test User',
        'bio': 'Athlete',
        'avatarUrl': null,
        'created_at': '2026-01-01T00:00:00Z',
      };
      final profile = UserProfile.fromJson(json);
      expect(profile.id, 'u1');
      expect(profile.displayName, 'Test User');
      expect(profile.createdAt, '2026-01-01T00:00:00Z');
    });
  });
}
