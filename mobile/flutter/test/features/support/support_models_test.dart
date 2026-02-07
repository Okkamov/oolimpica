import 'package:flutter_test/flutter_test.dart';
import 'package:oolimpica/features/support/data/models/support_models.dart';

void main() {
  group('Ticket', () {
    test('toJson and fromJson roundtrip', () {
      const ticket = Ticket(
        id: 't1',
        category: 'technical',
        priority: 'high',
        subject: 'App crashes on start',
        status: 'open',
        createdAt: '2026-01-10T09:00:00Z',
        updatedAt: '2026-01-10T09:00:00Z',
      );
      final json = ticket.toJson();
      expect(json['created_at'], '2026-01-10T09:00:00Z');
      expect(json['updated_at'], '2026-01-10T09:00:00Z');

      final restored = Ticket.fromJson(json);
      expect(restored.id, 't1');
      expect(restored.category, 'technical');
      expect(restored.priority, 'high');
      expect(restored.subject, 'App crashes on start');
      expect(restored.status, 'open');
    });
  });

  group('TicketMessage', () {
    test('toJson and fromJson roundtrip', () {
      const message = TicketMessage(
        id: 'msg1',
        ticketId: 't1',
        body: 'Here is more info about the crash',
        authorId: 'u1',
        createdAt: '2026-01-10T10:00:00Z',
      );
      final json = message.toJson();
      expect(json['ticket_id'], 't1');
      expect(json['author_id'], 'u1');

      final restored = TicketMessage.fromJson(json);
      expect(restored.id, 'msg1');
      expect(restored.body, 'Here is more info about the crash');
    });
  });

  group('CreateTicketRequest', () {
    test('toJson and fromJson roundtrip', () {
      const request = CreateTicketRequest(
        category: 'billing',
        priority: 'medium',
        subject: 'Billing issue',
        body: 'I was charged twice',
      );
      final json = request.toJson();
      final restored = CreateTicketRequest.fromJson(json);
      expect(restored.category, 'billing');
      expect(restored.priority, 'medium');
      expect(restored.subject, 'Billing issue');
      expect(restored.body, 'I was charged twice');
    });
  });

  group('ReportRequest', () {
    test('toJson and fromJson roundtrip', () {
      const report = ReportRequest(
        contentType: 'post',
        contentId: 'p123',
        reason: 'spam',
        description: 'This post is spam content',
      );
      final json = report.toJson();
      expect(json['content_type'], 'post');
      expect(json['content_id'], 'p123');

      final restored = ReportRequest.fromJson(json);
      expect(restored.contentType, 'post');
      expect(restored.contentId, 'p123');
      expect(restored.reason, 'spam');
      expect(restored.description, 'This post is spam content');
    });

    test('fromJson handles null description', () {
      final json = {
        'content_type': 'comment',
        'content_id': 'c456',
        'reason': 'harassment',
        'description': null,
      };
      final report = ReportRequest.fromJson(json);
      expect(report.description, isNull);
    });
  });
}
