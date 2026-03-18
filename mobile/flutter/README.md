# Oolimpica Mobile

Flutter mobile client for Oolimpica. The app covers activity discovery,
activity creation, live tracking, route display, media, messaging, and
route-section comparison on top of the shared backend API.

## Toolchain

- Flutter `3.27.4`
- Dart `3.6.x`

## Common Commands

```bash
flutter pub get
dart run build_runner build --delete-conflicting-outputs
flutter analyze
flutter test
flutter run
```

## CI Expectations

The CI pipeline validates the mobile app with the same sequence used locally:

```bash
flutter pub get
dart run build_runner build --delete-conflicting-outputs
git diff --exit-code
flutter analyze
flutter test
```

The `git diff --exit-code` step ensures generated files are committed after
model or Riverpod changes.

## Notes

- Generated code is checked in and must stay in sync with source changes.
- Map widgets may emit noisy tile-fetch logs in widget tests; those logs are
  expected as long as the test suite remains green.
