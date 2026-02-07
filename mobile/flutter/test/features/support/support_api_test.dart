import 'package:dio/dio.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:mocktail/mocktail.dart';
import 'package:oolimpica/core/network/api_client.dart';
import 'package:oolimpica/features/support/data/api/support_api.dart';
import 'package:oolimpica/features/support/data/models/support_models.dart';

class MockDio extends Mock implements Dio {}

void main() {
  late MockDio mockDio;
  late SupportApi supportApi;

  setUp(() {
    mockDio = MockDio();
    supportApi = SupportApi(mockDio);
  });

  setUpAll(() {
    registerFallbackValue(RequestOptions(path: ''));
  });

  final sampleTicketJson = {
    'id': 't1',
    'category': 'technical',
    'priority': 'high',
    'subject': 'App crash',
    'status': 'open',
    'created_at': '2026-01-10T09:00:00Z',
    'updated_at': '2026-01-10T09:00:00Z',
  };

  group('SupportApi', () {
    test('createTicket returns Ticket on success', () async {
      when(
        () => mockDio.post<Map<String, dynamic>>(
          '/support/tickets',
          data: any(named: 'data'),
        ),
      ).thenAnswer(
        (_) async => Response(
          data: sampleTicketJson,
          statusCode: 200,
          requestOptions: RequestOptions(path: '/support/tickets'),
        ),
      );

      final result = await supportApi.createTicket(
        const CreateTicketRequest(
          category: 'technical',
          priority: 'high',
          subject: 'App crash',
          body: 'Details here',
        ),
      );
      expect(result.id, 't1');
      expect(result.status, 'open');
    });

    test('listTickets returns list', () async {
      when(
        () => mockDio.get<List<dynamic>>(
          '/support/tickets',
          queryParameters: any(named: 'queryParameters'),
        ),
      ).thenAnswer(
        (_) async => Response(
          data: [sampleTicketJson],
          statusCode: 200,
          requestOptions: RequestOptions(path: '/support/tickets'),
        ),
      );

      final result = await supportApi.listTickets();
      expect(result, hasLength(1));
      expect(result.first.subject, 'App crash');
    });

    test('getTicket returns ticket', () async {
      when(
        () => mockDio.get<Map<String, dynamic>>('/support/tickets/t1'),
      ).thenAnswer(
        (_) async => Response(
          data: sampleTicketJson,
          statusCode: 200,
          requestOptions: RequestOptions(path: '/support/tickets/t1'),
        ),
      );

      final result = await supportApi.getTicket('t1');
      expect(result.id, 't1');
    });

    test('replyToTicket returns TicketMessage', () async {
      when(
        () => mockDio.post<Map<String, dynamic>>(
          '/support/tickets/t1/messages',
          data: any(named: 'data'),
        ),
      ).thenAnswer(
        (_) async => Response(
          data: {
            'id': 'msg1',
            'ticket_id': 't1',
            'body': 'My reply',
            'author_id': 'u1',
            'created_at': '2026-01-10T11:00:00Z',
          },
          statusCode: 200,
          requestOptions:
              RequestOptions(path: '/support/tickets/t1/messages'),
        ),
      );

      final result = await supportApi.replyToTicket('t1', 'My reply');
      expect(result.id, 'msg1');
      expect(result.body, 'My reply');
    });

    test('closeTicket returns updated ticket', () async {
      when(
        () => mockDio.post<Map<String, dynamic>>(
          '/support/tickets/t1/close',
        ),
      ).thenAnswer(
        (_) async => Response(
          data: {...sampleTicketJson, 'status': 'closed'},
          statusCode: 200,
          requestOptions:
              RequestOptions(path: '/support/tickets/t1/close'),
        ),
      );

      final result = await supportApi.closeTicket('t1');
      expect(result.status, 'closed');
    });

    test('reportContent completes without error', () async {
      when(
        () => mockDio.post<Map<String, dynamic>>(
          '/moderation/reports',
          data: any(named: 'data'),
        ),
      ).thenAnswer(
        (_) async => Response(
          data: <String, dynamic>{},
          statusCode: 200,
          requestOptions: RequestOptions(path: '/moderation/reports'),
        ),
      );

      await expectLater(
        supportApi.reportContent(
          const ReportRequest(
            contentType: 'post',
            contentId: 'p1',
            reason: 'spam',
          ),
        ),
        completes,
      );
    });

    test('createTicket throws ApiException on error', () async {
      when(
        () => mockDio.post<Map<String, dynamic>>(
          '/support/tickets',
          data: any(named: 'data'),
        ),
      ).thenThrow(
        DioException(
          response: Response(
            data: {'error': 'Bad request'},
            statusCode: 400,
            requestOptions: RequestOptions(path: '/support/tickets'),
          ),
          requestOptions: RequestOptions(path: '/support/tickets'),
        ),
      );

      expect(
        () => supportApi.createTicket(
          const CreateTicketRequest(
            category: 'test',
            priority: 'low',
            subject: 'Test',
            body: 'Test body',
          ),
        ),
        throwsA(isA<ApiException>()),
      );
    });
  });
}
