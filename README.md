# GEN Engineering Suite

**[Открыть портал / Open the portal](https://gen-engineering-suite.vercel.app/)**

GEN Suite объединяет 17 приложений из [`suite.json`](suite.json). Портал устанавливается как PWA и сохраняет каталог для просмотра без сети. Карточка в каталоге не означает, что приложение уже собрано или работает в браузере.

## Состояние / Status

- **Портал / Portal:** опубликован каталог 17 приложений. Для запуска редактора нужна отдельно проверенная сборка. / The 17-app catalog is deployed. Editor access requires separately tested builds.
- **GenCAD:** в репозитории есть Rust/egui-исходники и WASM-цель. Это не подтверждает готовность Windows, Classic 2014 или веб-сборки. / The repository has Rust/egui sources and a WASM target; availability of Windows, Classic 2014 and web builds is not yet asserted.
- **Другие приложения / Other apps:** исходники, лицензии и сборки проверяются отдельно по закреплённым ревизиям. / Each pinned source, licence and build is verified separately.

## Разработка / Development

```sh
node --test portal/build.test.mjs
node portal/build.mjs dist/portal
python -m http.server 8000 --directory dist/portal
```

Подробнее: [портал / portal](portal/README.md), [план и проверки / engineering requirements](AGENTS.md), [GitHub Actions](https://github.com/Genocide12/-GEN-Engineering-Suite/actions). Не заменяйте существующие команды заглушками и не выпускайте непроверенные артефакты. / Preserve real commands and only publish tested artifacts.

## Лицензии / Licences

Приложения сохраняют свои применимые лицензии, уведомления и сведения об источнике. Независимый проект; не связан с Autodesk. Не переносим фирменные или сторонние материалы без права на распространение. / Each app retains its applicable licences, notices and provenance. Independent project, not affiliated with Autodesk. Restricted marks and assets are not relicensed.
