# SigmaOS-shell-config

SigmaOS component inspired by the corresponding SigmaOS repository.
See `docs/ARCHITECTURE.md` in the main SigmaOS repository.

## Structure

- `src/lib.rs` — library implementation
- `src/main.rs` — CLI entry point
- `docs/` — architecture, principles, testing, security docs
- `COMPONENT.toml` — component manifest
- `tools-sigmaos.sh` — interconnect helper

## License

GPL-3.0-or-later
## Documentation

Wiki documentation is available in the SigmaOS Wiki Staging repository:

- [SigmaOS Wiki Staging](https://github.com/AaryanSinghChauhan09/sigmaos-wiki-staging#SigmaOS-shell-config) - Full Wiki documentation for all SigmaOS components


## Commands

```sh
usage: sigmaos-shell-config <command> [args]
commands:
  init                     write the default SigmaOS shell config
  show [file]              print config as TOML
  validate [file]          validate a config file
  module <name> <on|off>   enable/disable a bar module in the default config
  apply [dir]              apply config to a directory (default: user config dir)
  path                     show the default config path
```

Run `sigmaos-shell-config --help` (or with no arguments) for usage.

## What's next

- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

Related SigmaOS **Desktop** repositories:

- [SigmaOS-shell](https://github.com/AaryanSinghChauhan09/SigmaOS-shell) — SigmaOS desktop shell
- [SigmaOS-deskland](https://github.com/AaryanSinghChauhan09/SigmaOS-deskland) — SigmaOS Deskland desktop environment
- [SigmaOS-hyprland-titlebars](https://github.com/AaryanSinghChauhan09/SigmaOS-hyprland-titlebars) — SigmaOS Hyprland titlebars
- [SigmaOS-sddm](https://github.com/AaryanSinghChauhan09/SigmaOS-sddm) — SigmaOS display manager theme & config
- [SigmaOS-ui](https://github.com/AaryanSinghChauhan09/SigmaOS-ui) — SigmaOS UI toolkit
- [SigmaOS-theme-registry](https://github.com/AaryanSinghChauhan09/SigmaOS-theme-registry) — SigmaOS theme registry
- [SigmaOS-theme-marketplace](https://github.com/AaryanSinghChauhan09/SigmaOS-theme-marketplace) — SigmaOS theme marketplace
- [SigmaOS-themes-loops](https://github.com/AaryanSinghChauhan09/SigmaOS-themes-loops) — SigmaOS animated theme loops
- [SigmaOS-themes-intros](https://github.com/AaryanSinghChauhan09/SigmaOS-themes-intros) — SigmaOS boot & login theme intros
