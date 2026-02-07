import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:oolimpica/features/splash/presentation/screens/splash_screen.dart';

void main() {
  group('SplashScreen', () {
    testWidgets('renders brand name', (tester) async {
      await tester.pumpWidget(const MaterialApp(home: SplashScreen()));
      expect(find.text('Oolimpica'), findsOneWidget);
      expect(find.text('Compete. Track. Connect.'), findsOneWidget);
    });

    testWidgets('renders loading indicator', (tester) async {
      await tester.pumpWidget(const MaterialApp(home: SplashScreen()));
      expect(find.byType(CircularProgressIndicator), findsOneWidget);
    });
  });
}
