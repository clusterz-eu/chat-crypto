#!/usr/bin/env bash
# Makes the example app in the current folder take open_vodozemac from a release
# tag on GitHub, as an app would, instead of from this checkout.
set -euo pipefail
cat > pubspec_overrides.yaml <<YAML
dependency_overrides:
  open_vodozemac:
    git:
      url: https://github.com/$GITHUB_REPOSITORY.git
      ref: $1
      path: flutter
YAML
flutter pub get
