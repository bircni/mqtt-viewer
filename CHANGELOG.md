# Changelog - [mqtt-viewer](https://github.com/bircni/mqtt-viewer)

All notable changes to this project will be documented in this file. See [conventional commits](https://www.conventionalcommits.org/) for commit guidelines.

## [0.2.0](https://github.com/bircni/mqtt-viewer/compare/0.1.0..0.2.0) - 2026-11-30

### Bug Fixes

- show JSON payloads as they were sent - ([6fcbeb2](https://github.com/bircni/mqtt-viewer/commit/6fcbeb24ebfe6abdc6137b19e230093eb4c55502)) - bircni
- send a password without a user name on MQTT 5 - ([1f27793](https://github.com/bircni/mqtt-viewer/commit/1f27793a75c370b6ef8639bb79814b08114af141)) - bircni
- connect to the last used broker on start - ([da65090](https://github.com/bircni/mqtt-viewer/commit/da650903bdffc118716138733d6501227c03e6af)) - bircni
- bound unread and paused messages in memory ([#2](https://github.com/bircni/mqtt-viewer/issues/2)) - ([5ea2ef3](https://github.com/bircni/mqtt-viewer/commit/5ea2ef31db3c54d36dab898ba35ced88c950575b)) - bircni

### Continuous Integration

- Update CI workflow to remove push trigger - ([bda1cb9](https://github.com/bircni/mqtt-viewer/commit/bda1cb9d4aee6fdf78ffce2120ecba40eeaad585)) - bircni

### Features

- change subscriptions while connected and search with topic filters - ([1a8ed79](https://github.com/bircni/mqtt-viewer/commit/1a8ed79f151e4d0a2900cf1e87f80ba9225db3d6)) - bircni
- show broker information and combine charts - ([a701cf4](https://github.com/bircni/mqtt-viewer/commit/a701cf4b6e75a2bfe40ede66d19a36e61fb5b3db)) - bircni
- redesign the interface - ([8cb2929](https://github.com/bircni/mqtt-viewer/commit/8cb2929b48244371d46574cb7a3772fb992d2417)) - bircni

## [0.1.0] - 2026-11-26

### Continuous Integration

- run on Linux only - ([529de75](https://github.com/bircni/mqtt-viewer/commit/529de75ff4e59d868c178a44d41b7b503abaf4f6)) - bircni
- run three independent jobs instead of a dependency chain - ([81466e4](https://github.com/bircni/mqtt-viewer/commit/81466e4fbfb22009ea6a62ec05251d0f2f54387c)) - bircni
- build release files on request, draft the release before publishing it and check before tagging - ([9ed14e4](https://github.com/bircni/mqtt-viewer/commit/9ed14e474a8f16f3dca3de3402348f4ff364035c)) - bircni
- build the Windows archive and the macOS disk image on their own runners - ([0a84a22](https://github.com/bircni/mqtt-viewer/commit/0a84a228209422b6170222381162d8c685564319)) - bircni

### Documentation

- restructure the README with screenshots, add CONTRIBUTING and release tooling - ([6695370](https://github.com/bircni/mqtt-viewer/commit/6695370711b8ac16f015e080ca19ded5a812985c)) - bircni
- describe the packages and document icon and macOS releases - ([3f14076](https://github.com/bircni/mqtt-viewer/commit/3f14076b43bd076a7417b1192f21cb21b536adbb)) - bircni

### Features

- **(app)** add the egui application with tree, value, publish, chart and settings views - ([a9fb647](https://github.com/bircni/mqtt-viewer/commit/a9fb647caa5e79a4dbc56caa3f04e5bfedd42957)) - bircni
- **(app)** add window icon, publish topic prefill, load tools and documentation - ([0bc0cb8](https://github.com/bircni/mqtt-viewer/commit/0bc0cb80fb120b0ddbda8966e832bd5296bcb4d8)) - bircni
- **(core)** add connection worker, topic tree, decoders, recording and history store - ([416bbcd](https://github.com/bircni/mqtt-viewer/commit/416bbcd03bbbf2650027986ae476a3e55e13a991)) - bircni
- **(core)** cover TLS, WebSocket and MQTT 5, back off flapping connections and throttle tree refresh - ([745bf56](https://github.com/bircni/mqtt-viewer/commit/745bf563f536666706409b6eb132b01d276122af)) - bircni
- give up system subscriptions on brokers that reject them and make file dialogs testable - ([1aa87d2](https://github.com/bircni/mqtt-viewer/commit/1aa87d2aaf4099cdbe42b133afefdfbecc3edcd2)) - bircni
- expand new topics automatically, add keyboard shortcuts and show the version - ([5115d46](https://github.com/bircni/mqtt-viewer/commit/5115d4604c8e2c6ce5dc4e139150f6205215c6c8)) - bircni
- redraw the icon and package the app for Windows, macOS and Linux - ([5b5d249](https://github.com/bircni/mqtt-viewer/commit/5b5d24992739c9d6041521cdf5f4dd40fd3c74ca)) - bircni

### Tests

- prove replay, retained deletion, charts and stored history against a broker - ([f682aa4](https://github.com/bircni/mqtt-viewer/commit/f682aa4e981dde2073f0f3fbd2d816e788ea704e)) - bircni
- wait until the broker delivers to a client before another one publishes for it - ([211ceca](https://github.com/bircni/mqtt-viewer/commit/211ceca59286205202741b63c2d7188042043149)) - bircni
