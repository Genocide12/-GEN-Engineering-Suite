# Реальные веб-сборки GEN Suite

Матрица `gen-web-family.json` охватывает все 16 приложений, кроме GenCAD (для него свой CI).
Сборка не превращает нативное приложение в веб-приложение и не подтверждает полноту функций на телефоне.

| Приложение | Точка входа внутри `apps/<GenName>/` | Состояние |
|---|---|---|
| GenPhoto | `apps/genphoto-web/Trunk.toml` | Реальный редактор; отдельно существует загрузчик web-boot |
| GenVector | `apps/genvector-web/Trunk.toml` | Реальный редактор, включает WASM worker |
| GenFilm | `cargo xtask web` → `<target>/web/dist` | Реальный редактор, не все кодеки браузера равны настольным |
| GenLight | `cargo xtask web` → `<target>/web-site` | Реальный редактор с worker и браузерным хранилищем |
| GenPDF | `apps/genpdf-web/Trunk.toml` | Реальный редактор, включает OCR worker |
| GenEffect | `cargo xtask web` → `<target>/web/dist` | Реальный редактор с worker и собственной PWA |
| GenDesign | `apps/gendesign-web/Trunk.toml` | Есть веб-цель в исходниках |
| GenFig | `apps/genfig-web/Trunk.toml` | Есть веб-цель в исходниках |
| GenWord | `apps/genword-web/Trunk.toml` | Есть веб-цель в исходниках |
| GenSound | `apps/gensound-web/Trunk.toml` | Есть веб-цель; воспроизведение и запись проверять отдельно |
| GenDeck | `apps/gendeck-web/Trunk.toml` | Есть веб-редактор презентаций |
| GenGrid | `apps/gengrid-web/Trunk.toml` | Есть веб-цель в исходниках |
| GenTexture | `apps/gentexture-web/Trunk.toml` | Есть веб-цель; GPU и экспорт проверять отдельно |
| GenAnything | `apps/genanything-web/Trunk.toml` | Браузерный просмотрщик, не обещает полный нативный набор |
| GenSolid | `apps/gensolid-web/Trunk.toml` | Веб-цель существует; выпуск заблокирован до замены и проверки ассетов |
| GenArt | `frontend/apps/genart/app/index.html` | Vite UI для Tauri; независимого браузерного редактора нет |

Ручной запуск GitHub Actions **GEN family browser build verification** принимает один GEN-идентификатор или `all`.
По умолчанию тестируется GenDeck. Ветка `gen/web-family` при изменении workflow или его скриптов проверяет только GenDeck. Сборка требует совпадения исходной ревизии и хешей лицензии, фиксирует Rust
и lockfile, проверяет настоящие WASM и JS, добавляет лицензии и provenance в выходной каталог.
Chromium открывает приложение из подкаталога, проверяет успешный запрос WASM и видимый canvas на широком
и узком экране. GenDeck дополнительно создаёт слайд командой редактора и проверяет его название. Внешние сетевые запросы в тесте блокируются, секреты и персональные данные не используются.
Этот тест не подтверждает установку на iOS, работу кодеков, доступность всех инструментов или отсутствие
сетевых зависимостей в выпуске. Для публикации нужны отдельная проверка распространяемых ассетов,
разбор видимого брендинга и проверка основных действий, а не только открытие редактора.

Локально, с Trunk 0.22.2 в PATH для Trunk-приложений, rustup и Chrome:

```sh
python3 scripts/gen-web-family-test.py
python3 scripts/gen-web-family.py matrix all
python3 scripts/gen-web-family.py build GenDeck /tmp/GenDeck-build --install
npm --prefix scripts/gen-web-family-browser ci --ignore-scripts
CHROME_BIN=/path/to/chrome npm --prefix scripts/gen-web-family-browser test -- GenDeck /tmp/GenDeck-build
```

Сборки не публикуются этим workflow и не появляются автоматически в каталоге. После отдельного допуска используйте
сборку портала с готовой папкой `web-dist/GenDeck/` и параметром `--web=GenDeck`.
Оригинальные LICENSE, NOTICE, атрибуция, протоколы и совместимые внутренние идентификаторы не заменяются вслепую.
