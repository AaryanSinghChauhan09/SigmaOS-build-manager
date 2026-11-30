# SigmaOS-build-manager

Build system management for SigmaOS.

## Features

- **Build Systems**: Make, CMake, Meson, Cargo, Gradle, Maven, Autotools, Ninja
- **Build Profiles**: Debug, release, relwithdebinfo profiles with optimization levels
- **Profile Management**: Add, remove, list, set default profiles
- **Build History**: Track build results with timestamps
- **Parallel Jobs**: Configure parallel build jobs
- **JSON Persistence**: `$XDG_STATE_HOME/sigmaos/build-manager.json`

## CLI

```
sigmaos-build-manager add-profile <id> <name> <build-type> <opt> <jobs>
sigmaos-build-manager remove-profile <id>
sigmaos-build-manager list-profiles
sigmaos-build-manager set-default <id>
sigmaos-build-manager record-build <project> <system> <profile> [success]
sigmaos-build-manager history
sigmaos-build-manager path
```

## See Also

- [SigmaOS-cmake](https://github.com/AaryanSinghChauhan09/SigmaOS-cmake)
- [SigmaOS-make](https://github.com/AaryanSinghChauhan09/SigmaOS-make)
- [SigmaOS-ninja](https://github.com/AaryanSinghChauhan09/SigmaOS-ninja)
