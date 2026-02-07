import 'package:dio/dio.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:mocktail/mocktail.dart';
import 'package:oolimpica/core/network/api_client.dart';
import 'package:oolimpica/features/media/data/api/media_api.dart';
import 'package:oolimpica/features/media/data/models/media_models.dart';

class MockDio extends Mock implements Dio {}

void main() {
  late MockDio mockDio;
  late MediaApi mediaApi;

  setUp(() {
    mockDio = MockDio();
    mediaApi = MediaApi(mockDio);
  });

  setUpAll(() {
    registerFallbackValue(RequestOptions(path: ''));
  });

  group('MediaApi', () {
    test('initiateUpload returns MediaAsset on success', () async {
      when(
        () => mockDio.post<Map<String, dynamic>>(
          '/media/initiate',
          data: any(named: 'data'),
        ),
      ).thenAnswer(
        (_) async => Response(
          data: {
            'id': 'm1',
            'filename': 'photo.jpg',
            'content_type': 'image/jpeg',
            'url': 'https://cdn.example.com/photo.jpg',
            'thumbnail_url': null,
            'size_bytes': 1024,
            'created_at': '2026-01-15T10:00:00Z',
          },
          statusCode: 200,
          requestOptions: RequestOptions(path: '/media/initiate'),
        ),
      );

      final result = await mediaApi.initiateUpload(
        const InitiateUploadRequest(
          filename: 'photo.jpg',
          contentType: 'image/jpeg',
          sizeBytes: 1024,
        ),
      );
      expect(result.id, 'm1');
      expect(result.filename, 'photo.jpg');
    });

    test('getAsset returns MediaAsset', () async {
      when(
        () => mockDio.get<Map<String, dynamic>>('/media/m1'),
      ).thenAnswer(
        (_) async => Response(
          data: {
            'id': 'm1',
            'filename': 'photo.jpg',
            'content_type': 'image/jpeg',
            'url': 'https://cdn.example.com/photo.jpg',
            'thumbnail_url': null,
            'size_bytes': 1024,
            'created_at': '2026-01-15T10:00:00Z',
          },
          statusCode: 200,
          requestOptions: RequestOptions(path: '/media/m1'),
        ),
      );

      final result = await mediaApi.getAsset('m1');
      expect(result.id, 'm1');
    });

    test('listAssets returns list', () async {
      when(
        () => mockDio.get<List<dynamic>>(
          '/media',
          queryParameters: any(named: 'queryParameters'),
        ),
      ).thenAnswer(
        (_) async => Response(
          data: [
            {
              'id': 'm1',
              'filename': 'a.jpg',
              'content_type': 'image/jpeg',
              'url': 'https://cdn.example.com/a.jpg',
              'thumbnail_url': null,
              'size_bytes': 512,
              'created_at': '2026-01-15T10:00:00Z',
            },
          ],
          statusCode: 200,
          requestOptions: RequestOptions(path: '/media'),
        ),
      );

      final result = await mediaApi.listAssets();
      expect(result, hasLength(1));
      expect(result.first.filename, 'a.jpg');
    });

    test('initiateUpload throws ApiException on error', () async {
      when(
        () => mockDio.post<Map<String, dynamic>>(
          '/media/initiate',
          data: any(named: 'data'),
        ),
      ).thenThrow(
        DioException(
          response: Response(
            data: {'error': 'File too large'},
            statusCode: 413,
            requestOptions: RequestOptions(path: '/media/initiate'),
          ),
          requestOptions: RequestOptions(path: '/media/initiate'),
        ),
      );

      expect(
        () => mediaApi.initiateUpload(
          const InitiateUploadRequest(
            filename: 'big.zip',
            contentType: 'application/zip',
            sizeBytes: 999999999,
          ),
        ),
        throwsA(isA<ApiException>()),
      );
    });
  });
}
