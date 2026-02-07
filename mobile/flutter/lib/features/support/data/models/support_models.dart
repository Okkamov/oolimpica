import 'package:freezed_annotation/freezed_annotation.dart';

part 'support_models.freezed.dart';
part 'support_models.g.dart';

@freezed
class Ticket with _$Ticket {
  const factory Ticket({
    required String id,
    required String category,
    required String priority,
    required String subject,
    required String status,
    @JsonKey(name: 'created_at') required String createdAt,
    @JsonKey(name: 'updated_at') required String updatedAt,
  }) = _Ticket;

  factory Ticket.fromJson(Map<String, dynamic> json) =>
      _$TicketFromJson(json);
}

@freezed
class TicketMessage with _$TicketMessage {
  const factory TicketMessage({
    required String id,
    @JsonKey(name: 'ticket_id') required String ticketId,
    required String body,
    @JsonKey(name: 'author_id') required String authorId,
    @JsonKey(name: 'created_at') required String createdAt,
  }) = _TicketMessage;

  factory TicketMessage.fromJson(Map<String, dynamic> json) =>
      _$TicketMessageFromJson(json);
}

@freezed
class CreateTicketRequest with _$CreateTicketRequest {
  const factory CreateTicketRequest({
    required String category,
    required String priority,
    required String subject,
    required String body,
  }) = _CreateTicketRequest;

  factory CreateTicketRequest.fromJson(Map<String, dynamic> json) =>
      _$CreateTicketRequestFromJson(json);
}

@freezed
class ReportRequest with _$ReportRequest {
  const factory ReportRequest({
    @JsonKey(name: 'content_type') required String contentType,
    @JsonKey(name: 'content_id') required String contentId,
    required String reason,
    String? description,
  }) = _ReportRequest;

  factory ReportRequest.fromJson(Map<String, dynamic> json) =>
      _$ReportRequestFromJson(json);
}
