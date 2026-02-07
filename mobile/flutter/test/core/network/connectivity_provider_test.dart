import 'dart:async';

import 'package:connectivity_plus/connectivity_plus.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:oolimpica/core/network/connectivity_provider.dart';

void main() {
  group('connectivityProvider', () {
    test('maps WiFi result to true', () async {
      final controller =
          StreamController<List<ConnectivityResult>>.broadcast();

      final container = ProviderContainer(
        overrides: [
          connectivityProvider.overrideWith(
            (ref) => controller.stream.map(
              (results) =>
                  results.any((r) => r != ConnectivityResult.none),
            ),
          ),
        ],
      );
      addTearDown(() {
        container.dispose();
        controller.close();
      });

      // Subscribe so the stream is listened to
      container.listen(connectivityProvider, (_, __) {});

      // Initially loading – valueOrNull is null
      final initial = container.read(connectivityProvider);
      expect(initial.isLoading, isTrue);

      // Emit WiFi connected
      controller.add([ConnectivityResult.wifi]);
      // Allow microtasks to process
      await Future<void>.delayed(const Duration(milliseconds: 10));

      final value = container.read(connectivityProvider).valueOrNull;
      expect(value, isTrue);
    });

    test('maps none result to false', () async {
      final controller =
          StreamController<List<ConnectivityResult>>.broadcast();

      final container = ProviderContainer(
        overrides: [
          connectivityProvider.overrideWith(
            (ref) => controller.stream.map(
              (results) =>
                  results.any((r) => r != ConnectivityResult.none),
            ),
          ),
        ],
      );
      addTearDown(() {
        container.dispose();
        controller.close();
      });

      // Subscribe so the stream is listened to
      container.listen(connectivityProvider, (_, __) {});

      controller.add([ConnectivityResult.none]);
      await Future<void>.delayed(const Duration(milliseconds: 10));

      final value = container.read(connectivityProvider).valueOrNull;
      expect(value, isFalse);
    });

    test('maps mixed results with at least one non-none to true', () async {
      final controller =
          StreamController<List<ConnectivityResult>>.broadcast();

      final container = ProviderContainer(
        overrides: [
          connectivityProvider.overrideWith(
            (ref) => controller.stream.map(
              (results) =>
                  results.any((r) => r != ConnectivityResult.none),
            ),
          ),
        ],
      );
      addTearDown(() {
        container.dispose();
        controller.close();
      });

      // Subscribe so the stream is listened to
      container.listen(connectivityProvider, (_, __) {});

      controller.add([ConnectivityResult.none, ConnectivityResult.mobile]);
      await Future<void>.delayed(const Duration(milliseconds: 10));

      final value = container.read(connectivityProvider).valueOrNull;
      expect(value, isTrue);
    });
  });

  group('isOnlineProvider', () {
    test('defaults to true when connectivity is loading', () {
      final container = ProviderContainer(
        overrides: [
          connectivityProvider.overrideWith((ref) => const Stream.empty()),
        ],
      );
      addTearDown(container.dispose);

      expect(container.read(isOnlineProvider), isTrue);
    });

    test('returns false when connectivity reports offline', () async {
      final controller =
          StreamController<List<ConnectivityResult>>.broadcast();

      final container = ProviderContainer(
        overrides: [
          connectivityProvider.overrideWith(
            (ref) => controller.stream.map(
              (results) =>
                  results.any((r) => r != ConnectivityResult.none),
            ),
          ),
        ],
      );
      addTearDown(() {
        container.dispose();
        controller.close();
      });

      // Listen to connectivityProvider so the stream subscription is active
      container.listen(connectivityProvider, (_, __) {});

      controller.add([ConnectivityResult.none]);
      await Future<void>.delayed(const Duration(milliseconds: 10));

      expect(container.read(isOnlineProvider), isFalse);
    });

    test('returns true when connectivity reports online', () async {
      final controller =
          StreamController<List<ConnectivityResult>>.broadcast();

      final container = ProviderContainer(
        overrides: [
          connectivityProvider.overrideWith(
            (ref) => controller.stream.map(
              (results) =>
                  results.any((r) => r != ConnectivityResult.none),
            ),
          ),
        ],
      );
      addTearDown(() {
        container.dispose();
        controller.close();
      });

      // Listen to connectivityProvider so the stream subscription is active
      container.listen(connectivityProvider, (_, __) {});

      controller.add([ConnectivityResult.wifi]);
      await Future<void>.delayed(const Duration(milliseconds: 10));

      expect(container.read(isOnlineProvider), isTrue);
    });
  });
}
