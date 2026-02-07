import 'package:flutter_test/flutter_test.dart';
import 'package:oolimpica/core/network/api_client.dart';

void main() {
  group('ApiException', () {
    test('isUnauthorized for 401', () {
      const e = ApiException(statusCode: 401, message: 'expired');
      expect(e.isUnauthorized, isTrue);
      expect(e.isNotFound, isFalse);
    });

    test('isNotFound for 404', () {
      const e = ApiException(statusCode: 404, message: 'not found');
      expect(e.isNotFound, isTrue);
    });

    test('isConflict for 409', () {
      const e = ApiException(statusCode: 409, message: 'conflict');
      expect(e.isConflict, isTrue);
    });

    test('toString includes status and message', () {
      const e = ApiException(statusCode: 500, message: 'server error');
      expect(e.toString(), contains('500'));
      expect(e.toString(), contains('server error'));
    });
  });
}
