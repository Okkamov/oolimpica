import 'dart:developer' as dev;
import 'package:dio/dio.dart';

class OolimpicaLoggingInterceptor extends Interceptor {
  const OolimpicaLoggingInterceptor();

  @override
  void onRequest(RequestOptions options, RequestInterceptorHandler handler) {
    dev.log('→ ${options.method} ${options.uri}', name: 'HTTP');
    handler.next(options);
  }

  @override
  void onResponse(Response<dynamic> response, ResponseInterceptorHandler handler) {
    dev.log('← ${response.statusCode} ${response.requestOptions.method} ${response.requestOptions.uri}', name: 'HTTP');
    handler.next(response);
  }

  @override
  void onError(DioException err, ErrorInterceptorHandler handler) {
    dev.log('✗ ${err.response?.statusCode ?? "N/A"} ${err.requestOptions.method} ${err.requestOptions.uri}', name: 'HTTP');
    handler.next(err);
  }
}
