import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:oolimpica/core/network/api_client.dart';
import 'package:oolimpica/features/support/data/models/support_models.dart';

final supportApiProvider = Provider<SupportApi>((ref) {
  return SupportApi(ref.read(apiClientProvider));
});

class SupportApi {
  SupportApi(this._dio);
  final Dio _dio;

  Future<Ticket> createTicket(CreateTicketRequest request) async {
    try {
      final response = await _dio.post<Map<String, dynamic>>(
        '/support/tickets',
        data: request.toJson(),
      );
      return Ticket.fromJson(response.data!);
    } on DioException catch (e) {
      if (e.response != null) throw ApiException.fromResponse(e.response!);
      rethrow;
    }
  }

  Future<List<Ticket>> listTickets({
    String? status,
    int limit = 20,
    int offset = 0,
  }) async {
    try {
      final queryParams = <String, dynamic>{
        'limit': limit,
        'offset': offset,
      };
      if (status != null) queryParams['status'] = status;

      final response = await _dio.get<List<dynamic>>(
        '/support/tickets',
        queryParameters: queryParams,
      );
      return (response.data ?? [])
          .cast<Map<String, dynamic>>()
          .map(Ticket.fromJson)
          .toList();
    } on DioException catch (e) {
      if (e.response != null) throw ApiException.fromResponse(e.response!);
      rethrow;
    }
  }

  Future<Ticket> getTicket(String id) async {
    try {
      final response = await _dio.get<Map<String, dynamic>>(
        '/support/tickets/$id',
      );
      return Ticket.fromJson(response.data!);
    } on DioException catch (e) {
      if (e.response != null) throw ApiException.fromResponse(e.response!);
      rethrow;
    }
  }

  Future<TicketMessage> replyToTicket(String id, String body) async {
    try {
      final response = await _dio.post<Map<String, dynamic>>(
        '/support/tickets/$id/messages',
        data: {'body': body},
      );
      return TicketMessage.fromJson(response.data!);
    } on DioException catch (e) {
      if (e.response != null) throw ApiException.fromResponse(e.response!);
      rethrow;
    }
  }

  Future<Ticket> closeTicket(String id) async {
    try {
      final response = await _dio.post<Map<String, dynamic>>(
        '/support/tickets/$id/close',
      );
      return Ticket.fromJson(response.data!);
    } on DioException catch (e) {
      if (e.response != null) throw ApiException.fromResponse(e.response!);
      rethrow;
    }
  }

  Future<void> reportContent(ReportRequest request) async {
    try {
      await _dio.post<Map<String, dynamic>>(
        '/moderation/reports',
        data: request.toJson(),
      );
    } on DioException catch (e) {
      if (e.response != null) throw ApiException.fromResponse(e.response!);
      rethrow;
    }
  }
}
