import 'package:dio/dio.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:mocktail/mocktail.dart';
import 'package:oolimpica/core/network/api_client.dart';
import 'package:oolimpica/features/auth/data/api/auth_api.dart';
import 'package:oolimpica/features/auth/data/models/auth_models.dart';

class MockDio extends Mock implements Dio {}

void main() {
  late MockDio mockDio;
  late AuthApi authApi;

  setUp(() {
    mockDio = MockDio();
    authApi = AuthApi(mockDio);
  });

  setUpAll(() {
    registerFallbackValue(RequestOptions(path: ''));
  });

  group('AuthApi', () {
    test('login returns TokenPair on success', () async {
      when(
        () => mockDio.post<Map<String, dynamic>>(
          '/auth/login',
          data: any(named: 'data'),
        ),
      ).thenAnswer(
        (_) async => Response(
          data: {
            'access_token': 'a',
            'refresh_token': 'r',
            'expires_at': 123,
          },
          statusCode: 200,
          requestOptions: RequestOptions(path: '/auth/login'),
        ),
      );

      final result = await authApi.login(
        const LoginRequest(email: 'a@b.com', password: 'pass'),
      );
      expect(result.accessToken, 'a');
      expect(result.refreshToken, 'r');
    });

    test('login throws ApiException on 401', () async {
      when(
        () => mockDio.post<Map<String, dynamic>>(
          '/auth/login',
          data: any(named: 'data'),
        ),
      ).thenThrow(
        DioException(
          response: Response(
            data: {'error': 'Invalid credentials'},
            statusCode: 401,
            requestOptions: RequestOptions(path: '/auth/login'),
          ),
          requestOptions: RequestOptions(path: '/auth/login'),
        ),
      );

      expect(
        () => authApi.login(
          const LoginRequest(email: 'a@b.com', password: 'bad'),
        ),
        throwsA(isA<ApiException>()),
      );
    });

    test('register returns response on success', () async {
      when(
        () => mockDio.post<Map<String, dynamic>>(
          '/auth/register',
          data: any(named: 'data'),
        ),
      ).thenAnswer(
        (_) async => Response(
          data: {'user_id': 'u1', 'email': 'a@b.com'},
          statusCode: 200,
          requestOptions: RequestOptions(path: '/auth/register'),
        ),
      );

      final result = await authApi.register(
        const RegisterRequest(email: 'a@b.com', password: 'pass'),
      );
      expect(result['user_id'], 'u1');
    });

    test('getMe returns UserProfile', () async {
      when(() => mockDio.get<Map<String, dynamic>>('/users/me')).thenAnswer(
        (_) async => Response(
          data: {'id': 'u1', 'email': 'a@b.com'},
          statusCode: 200,
          requestOptions: RequestOptions(path: '/users/me'),
        ),
      );

      final profile = await authApi.getMe();
      expect(profile.id, 'u1');
      expect(profile.email, 'a@b.com');
    });
  });
}
