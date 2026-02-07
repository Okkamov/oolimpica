import 'package:dio/dio.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:mocktail/mocktail.dart';
import 'package:oolimpica/core/network/api_client.dart';
import 'package:oolimpica/features/notifications/data/api/notification_api.dart';

class MockDio extends Mock implements Dio {}

void main() {
  late MockDio mockDio;
  late NotificationApi notificationApi;

  setUp(() {
    mockDio = MockDio();
    notificationApi = NotificationApi(mockDio);
  });

  setUpAll(() {
    registerFallbackValue(RequestOptions(path: ''));
  });

  group('NotificationApi', () {
    test('listNotifications returns list on success', () async {
      when(
        () => mockDio.get<List<dynamic>>(
          '/notifications',
          queryParameters: any(named: 'queryParameters'),
        ),
      ).thenAnswer(
        (_) async => Response(
          data: [
            {
              'id': 'n1',
              'type': 'message',
              'title': 'Hello',
              'body': 'World',
              'is_read': false,
              'created_at': '2026-01-20T14:30:00Z',
            },
          ],
          statusCode: 200,
          requestOptions: RequestOptions(path: '/notifications'),
        ),
      );

      final result = await notificationApi.listNotifications();
      expect(result, hasLength(1));
      expect(result.first.title, 'Hello');
      expect(result.first.isRead, false);
    });

    test('markRead completes without error', () async {
      when(
        () => mockDio.post<void>('/notifications/n1/read'),
      ).thenAnswer(
        (_) async => Response(
          statusCode: 200,
          requestOptions: RequestOptions(path: '/notifications/n1/read'),
        ),
      );

      await expectLater(
        notificationApi.markRead('n1'),
        completes,
      );
    });

    test('markAllRead completes without error', () async {
      when(
        () => mockDio.post<void>('/notifications/read-all'),
      ).thenAnswer(
        (_) async => Response(
          statusCode: 200,
          requestOptions: RequestOptions(path: '/notifications/read-all'),
        ),
      );

      await expectLater(
        notificationApi.markAllRead(),
        completes,
      );
    });

    test('listNotifications throws ApiException on error', () async {
      when(
        () => mockDio.get<List<dynamic>>(
          '/notifications',
          queryParameters: any(named: 'queryParameters'),
        ),
      ).thenThrow(
        DioException(
          response: Response(
            data: {'error': 'Unauthorized'},
            statusCode: 401,
            requestOptions: RequestOptions(path: '/notifications'),
          ),
          requestOptions: RequestOptions(path: '/notifications'),
        ),
      );

      expect(
        () => notificationApi.listNotifications(),
        throwsA(isA<ApiException>()),
      );
    });
  });
}
