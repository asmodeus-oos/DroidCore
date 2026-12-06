# DroidCore Android Companion Agent

Kotlin/Compose Android agent providing privileged on-device operations. Optional
capability provider; core ADB features work without it (ADR-004).

## Requirements

- Android Studio (or Android SDK + Gradle).
- Android SDK platform 35, build-tools, platform-tools.
- JDK 17.

## Build

```sh
cd apps/android-agent
./gradlew :app:assembleDebug
./gradlew :app:assembleRelease
```

## Notes

- minSdk 24, targetSdk/compileSdk 35.
- Dependencies: Compose, AndroidX lifecycle/navigation, Room, DataStore,
  WorkManager, security-crypto, Coroutines.
- Android Keystore integration point: `KeystoreHelper`.
- Build verification requires the Android SDK (not available in this environment);
  CI Android job is scaffolded but disabled until SDK setup is finalized.
