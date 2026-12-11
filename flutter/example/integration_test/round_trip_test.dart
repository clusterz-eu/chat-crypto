// The package's round trip, run inside an app on a phone or simulator, where
// the library comes from the release binaries.
import 'package:integration_test/integration_test.dart';

import '../../test/round_trip_test.dart' as round_trip;

void main() {
  IntegrationTestWidgetsFlutterBinding.ensureInitialized();
  round_trip.main();
}
