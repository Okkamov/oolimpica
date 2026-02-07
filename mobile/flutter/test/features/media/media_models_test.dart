import 'package:flutter_test/flutter_test.dart';
import 'package:oolimpica/features/media/data/models/media_models.dart';

void main() {
  group('MediaAsset', () {
    test('toJson and fromJson roundtrip', () {
      const asset = MediaAsset(
        id: 'm1',
        filename: 'photo.jpg',
        contentType: 'image/jpeg',
        url: 'https://cdn.example.com/photo.jpg',
        thumbnailUrl: 'https://cdn.example.com/photo_thumb.jpg',
        sizeBytes: 102400,
        createdAt: '2026-01-15T10:00:00Z',
      );
      final json = asset.toJson();
      expect(json['content_type'], 'image/jpeg');
      expect(json['thumbnail_url'], 'https://cdn.example.com/photo_thumb.jpg');
      expect(json['size_bytes'], 102400);

      final restored = MediaAsset.fromJson(json);
      expect(restored.id, 'm1');
      expect(restored.filename, 'photo.jpg');
      expect(restored.contentType, 'image/jpeg');
      expect(restored.url, 'https://cdn.example.com/photo.jpg');
      expect(restored.thumbnailUrl, 'https://cdn.example.com/photo_thumb.jpg');
      expect(restored.sizeBytes, 102400);
    });

    test('fromJson handles null thumbnailUrl', () {
      final json = {
        'id': 'm2',
        'filename': 'doc.pdf',
        'content_type': 'application/pdf',
        'url': 'https://cdn.example.com/doc.pdf',
        'thumbnail_url': null,
        'size_bytes': 2048,
        'created_at': '2026-02-01T12:00:00Z',
      };
      final asset = MediaAsset.fromJson(json);
      expect(asset.thumbnailUrl, isNull);
      expect(asset.sizeBytes, 2048);
    });
  });

  group('InitiateUploadRequest', () {
    test('toJson and fromJson roundtrip', () {
      const request = InitiateUploadRequest(
        filename: 'video.mp4',
        contentType: 'video/mp4',
        sizeBytes: 5242880,
      );
      final json = request.toJson();
      expect(json['content_type'], 'video/mp4');
      expect(json['size_bytes'], 5242880);

      final restored = InitiateUploadRequest.fromJson(json);
      expect(restored.filename, 'video.mp4');
      expect(restored.contentType, 'video/mp4');
      expect(restored.sizeBytes, 5242880);
    });
  });
}
