# Редактор наследуемой внешности — план реализации

> Для исполнителя: выполнять задачи по одной и отмечать пункты. Каждая задача заканчивается собственной проверкой.

**Цель:** Добавить визуальный конструктор основателя, чьи размеры, форма, цвета и рисунок записаны в геноме, наследуются при скрещивании и передаются в .fsh и .roe.

**Архитектура:** Геном остаётся единственным источником внешности. Редактор задаёт пары наследуемых значений, строит из них обычный Appearance для предпросмотра, а отрисовщик использует измерения всех плавников. Обменные файлы продолжают передавать полный Genome; созданный основатель экспортируется в .fsh, выводок — в .roe.

**Стек:** Rust, egui, Bevy, serde.

**Спецификация:** ../specs/2026-12-04-visual-fish-editor-design.md

## Общие ограничения

- Не хранить ручное визуальное переопределение отдельно от наследуемого генома.
- Редактор должен создавать основателя, доступного для скрещивания.
- .fsh хранит геном одной отредактированной рыбы; .roe хранит геномы мальков после скрещивания.
- Сохранять чтение старых .fsh, .roe и файлов питомника.
- Описание внешности, измерения и «Сравнение с выставочным стандартом» видны постоянно и обновляются при изменении ползунков.
- Количественные признаки имеют две копии; созданная рыба получает одинаковое выбранное значение в обе копии.

## Особое внимание при проверке

- Старые lines.json, .fsh и .roe без новых размеров плавников загружаются с нейтральным масштабом 100%.
- Потомок наследует материнскую и отцовскую копии размеров и сохраняет валидный геном.
- Половые различия не меняют выбранные значения и не дают значений за установленными границами.
- Экспорт созданного основателя в .fsh сохраняет весь геном; существующий запрет для стандартных и удалённых из выводка рыб остаётся.
- Перемещение любого ползунка обновляет описание, измерения и сравнение со стандартом до сохранения основателя.

---

### Задача 1: Наследуемые размеры плавников и управление внешностью через GenotypeSpec

**Файлы:**
- Изменить: src/lineage/morphology.rs
- Изменить: src/lineage/appearance.rs
- Изменить: src/lineage.rs
- Изменить: src/lineage/designer.rs
- Проверка: src/lineage/tests.rs

**Интерфейсы:**
- Добавить VisualMeasure с вариантами BodyLength, BodyDepth, TailLength, TailAngle, DorsalHeight, DorsalLength, AnalScale, PectoralScale, PelvicScale.
- Добавить GenotypeSpec::visual_measure(self, measure: VisualMeasure) -> [u8; 2] и GenotypeSpec::set_visual_measure(&mut self, measure: VisualMeasure, value: u8) -> Result<(), &'static str>. Второй метод записывает одинаковое значение в обе копии.
- Диапазоны корпуса и спинного плавника берутся из текущего BodyMeasure; хвост — из текущих ограничений Selection (20–110% длины корпуса, 20–120°). Новые масштабы анального, грудных и брюшных плавников задаются в диапазоне 50–200%, где 100% — исходный размер отрисовщика.
- Добавить GenotypeSpec::set_body_color([u8; 3]), set_fin_color([u8; 3]) и set_tail_form(TailForm). Каждая ручная установка сохраняет выбранный фенотип в обеих наследуемых копиях; шаблон рисунка загружает существующий Strain.
- Новые парные размеры по умолчанию равны 100%, участвуют в Morphology::cross, Morphology::inherited и valid, и декодируются из старых геномов со значением по умолчанию.

- [ ] Написать тест visual_measure_edits_set_both_copies_and_cross_by_parent в src/lineage/tests.rs: два основателя с разными значениями дают потомка, чья материнская и отцовская копии совпадают с одной копией каждого родителя; possible_child принимает потомка.
- [ ] Запустить cargo test --release visual_measure_edits_set_both_copies_and_cross_by_parent и проверить, что тест падает на отсутствующем API или наследовании.
- [ ] Добавить новые поля размеров и валидацию в Morphology; подключить пары в Genome::offspring, Genome::possible_child, Morphology::inherited, Morphology::valid и Appearance.
- [ ] Добавить нужные операции GenotypeSpec для парных размеров, цветов и формы хвоста; оставить существующие операции генотипа доступными.
- [ ] Запустить cargo test --release visual_measure_edits_set_both_copies_and_cross_by_parent; ожидать PASS.
- [ ] Добавить тест old_genomes_default_new_fin_scales_to_neutral в src/lineage/tests.rs: JSON генома без новых полей декодируется, а три новых масштаба равны 100%.
- [ ] Запустить cargo test --release old_genomes_default_new_fin_scales_to_neutral; ожидать PASS.
- [ ] Добавить тест visual_color_form_and_measure_values_remain_parental_in_crosses в src/lineage/tests.rs: потомок получает допустимую материнскую и отцовскую копии изменённых цвета, формы хвоста и размеров.
- [ ] Добавить тест visual_measure_setter_rejects_values_outside_supported_ranges в src/lineage/tests.rs: значения за диапазонами корпуса, хвоста и новых размеров отклоняются.
- [ ] Добавить тест visual_measures_remain_valid_for_both_sexes_at_range_endpoints в src/lineage/tests.rs: минимальные и максимальные значения строят валидный геном для обоих полов и дают допустимые измерения.
- [ ] Запустить cargo test --release visual_color_form_and_measure_values_remain_parental_in_crosses, cargo test --release visual_measure_setter_rejects_values_outside_supported_ranges и cargo test --release visual_measures_remain_valid_for_both_sexes_at_range_endpoints; ожидать PASS.
- [ ] Зафиксировать задачу отдельным коммитом.

### Задача 2: Отрисовка изменяемых анального, грудных и брюшных плавников

**Файлы:**
- Изменить: src/fish_art/line_motion.rs
- Изменить: src/fish_art/pelvic.rs
- Изменить: src/fish_art/line_skin.rs
- Проверка: src/fish_art/line_tests.rs

**Интерфейсы:**
- Appearance из задачи 1 предоставляет anal_scale_pct, pectoral_scale_pct и pelvic_scale_pct в диапазоне 50–200, с нейтральным значением 100.
- Размеры меняют свободную часть соответствующего плавника; точки крепления к телу и масштаб корпуса остаются прежними.

- [ ] Написать тесты edited_pectoral_and_pelvic_scales_change_fin_bounds и edited_anal_scale_changes_fin_outline в src/fish_art/line_tests.rs: у обоих полов масштаб 150% увеличивает внешний размер соответствующего плавника относительно 100%, не меняя длину корпуса.
- [ ] Запустить cargo test --release edited_pectoral_and_pelvic_scales_change_fin_bounds и cargo test --release edited_anal_scale_changes_fin_outline; убедиться, что проверки фиксируют отсутствующий эффект.
- [ ] Применить масштабы при построении mesh грудных и брюшных плавников и профиля анального плавника; оставить положения крепления и движение плавников прежними.
- [ ] Запустить оба целевых теста; ожидать PASS.
- [ ] Запустить cargo test --release line_tests; проверить, что прежние проверки формы и движения рыб проходят.
- [ ] Зафиксировать задачу отдельным коммитом.

### Задача 3: Визуальный режим редактора, описание и сравнение со стандартом

**Файлы:**
- Изменить: src/lines_ui/editor.rs
- Изменить: src/lines_ui.rs
- Проверка: src/lines_ui/tests.rs

**Интерфейсы:**
- Добавить EditorMode::{Appearance, Genotype} в состояние Editor; новый основатель по умолчанию открывается в Appearance, текущие генетические поля сохраняются в Genotype.
- В визуальном режиме показать выбор пола и шаблона рисунка, ползунки для всех VisualMeasure, цвет корпуса и плавников и список форм TailForm::ALL. Установка ползунка использует GenotypeSpec::set_visual_measure.
- В предпросмотре под рыбкой постоянно показывать look.description(), строку измерений и выбранный TailForm с результатом field_guide::standard_comparison; блок сравнения не должен быть свёрнут по умолчанию или скрыт.
- Кнопка сохранения создаёт обычного основателя через BreedingRoom::create_founder, выбирает его в паре и возвращает в питомник. Переключение в режим генотипа оставляет существующие наследуемые поля доступными.

- [ ] Добавить UI-тест appearance_editor_shows_live_description_measurements_and_standard_comparison в src/lines_ui/tests.rs: проверить, что отрисованный экран содержит описание, текущие измерения и заголовок сравнения со стандартом.
- [ ] Запустить cargo test --release appearance_editor_shows_live_description_measurements_and_standard_comparison; ожидать, что тест падает на отсутствующей панели.
- [ ] Добавить режим Appearance, его визуальные controls и постоянно видимый блок предпросмотра; сохранить существующий редактор под Genotype.
- [ ] Запустить cargo test --release appearance_editor_shows_live_description_measurements_and_standard_comparison; ожидать PASS.
- [ ] Добавить UI-тест appearance_editor_saves_a_breedable_founder_with_edited_genome: сохранить настроенную рыбу, подтвердить значения генома и доступность выбора в паре.
- [ ] Запустить cargo test --release appearance_editor_saves_a_breedable_founder_with_edited_genome; ожидать PASS.
- [ ] Добавить UI-тест appearance_editor_slider_refreshes_measurements_and_standard_values в src/lines_ui/tests.rs: изменить ползунок между двумя кадрами и проверить изменение соответствующей строки измерений и значения сравнения.
- [ ] Запустить cargo test --release appearance_editor_slider_refreshes_measurements_and_standard_values; ожидать PASS.
- [ ] Зафиксировать задачу отдельным коммитом.

### Задача 4: Обмен .fsh и .roe для визуальных основателей и потомства

**Файлы:**
- Изменить: src/breeding_room/fish_files.rs
- Изменить: src/breeding_room/roe.rs
- Изменить: src/lines_ui/records.rs
- Изменить: src/lines_ui/roe.rs
- Проверка: src/lines_ui/records/tests.rs и src/lines_ui/tests.rs

**Интерфейсы:**
- BreedingRoom::can_export_fsh(id) возвращает true для неотбракованных потомков и для Birth::Designed; стандартные и отбракованные рыбы не экспортируются.
- Новые генетические размеры требуют GGFSH 6 и GGROE 5; текущие версии .fsh 1–5 и .roe 1–4 продолжают декодироваться.
- .fsh экспортирует имя и полный Genome основателя. .roe сохраняет Genome каждого малька, унаследовавшего новые признаки.

- [ ] Добавить тест designed_founder_fsh_roundtrip_preserves_visual_genome в src/lines_ui/tests.rs: экспортировать созданного основателя, декодировать файл и сравнить геном, размеры и цвета.
- [ ] Запустить cargo test --release designed_founder_fsh_roundtrip_preserves_visual_genome; убедиться, что он падает из-за запрета экспорта основателя или неверной версии.
- [ ] Разрешить .fsh для Birth::Designed; добавить заголовок версии 6 и вычислять минимальную версию по новым измерениям генома.
- [ ] Добавить тест roe_roundtrip_preserves_inherited_visual_measures в src/lines_ui/tests.rs: скрестить отредактированных родителей, экспортировать и импортировать выводок, сравнить новые пары измерений.
- [ ] Запустить cargo test --release roe_roundtrip_preserves_inherited_visual_measures; убедиться, что проверка ловит отсутствие версии 5 или потерю полей.
- [ ] Добавить GGROE 5, вычислять нужную версию для новых признаков и сохранить текущую совместимость версий 1–4.
- [ ] Показать кнопку экспорта .fsh для созданных основателей в карточке рыбы и оставить её недоступной для стандартных рыб.
- [ ] Обновить тест inspector_hides_fsh_export_for_standard_and_editor_fish в src/lines_ui/records/tests.rs: стандартные рыбы остаются без кнопки, основатель, созданный в редакторе, получает её.
- [ ] Добавить тест old_fsh_and_roe_versions_default_new_fin_scales в src/lines_ui/tests.rs: прочитать прежние версии .fsh и .roe и проверить нейтральное значение новых размеров.
- [ ] Добавить тест fsh_export_availability_distinguishes_designed_bred_and_culled_fish в src/lines_ui/records/tests.rs: основатель и неотбракованный потомок доступны для экспорта, стандартная рыба и отбракованный потомок — нет.
- [ ] Запустить cargo test --release old_fsh_and_roe_versions_default_new_fin_scales и cargo test --release fsh_export_availability_distinguishes_designed_bred_and_culled_fish; ожидать PASS.
- [ ] Запустить оба целевых теста и существующие проверки экспорта и импорта .fsh/.roe; ожидать PASS.
- [ ] Зафиксировать задачу отдельным коммитом.

## Финальная проверка

- [ ] Запустить cargo test --release из корня проекта.
- [ ] Проверить вручную экран редактора: оба пола, минимальные и максимальные значения ползунков, описание, измерения и сравнение со стандартом.
- [ ] Создать отредактированных родителей, скрестить их, экспортировать основателя в .fsh и выводок в .roe, импортировать оба файла и сравнить отображаемую внешность.
- [ ] Обновить короткую спецификацию фактическими именами полей и версий после реализации.

### Продолжение: закрытие редактора и новые формы спинного плавника

**Дополнительные файлы:** `src/lineage/forms.rs`, `src/lineage/appearance.rs`, `src/lineage/designer.rs`, `src/lineage.rs`, `src/lineage/morphology.rs`, `src/fish_art/line_motion.rs`, `src/fish_art/line_motion/fan.rs`, `src/fish_art/line_motion/show_reference.rs`, `src/fish_art/line_skin.rs`, `src/lines_ui/editor.rs`, `assets/translations.en.json`, форматы `.fsh/.roe`.

- [ ] Ввести наследуемую `DorsalForm` с обычным/старым вариантом по умолчанию и формами силуэта, повторяющими шесть предоставленных фото; добавить выбор формы независимо от формы хвоста и сравнения со стандартом.
- [ ] Связать форму спинного с реальной геометрией взрослой рыбы и предпросмотра; сохранить независимое масштабирование высоты и длины; расширить диапазоны промеров, чтобы редактор позволял заметно меньший и более крупный плавник.
- [ ] Добавить отдельные наследуемые цвета головы, хвоста, анального и брюшных плавников; использовать существующие каналы корпуса, спинного и грудных плавников там, где это не меняет генотип без действия пользователя.
- [ ] Сохранять цвета и форму через .fsh/.roe с повышением минимальных версий при ненейтральных новых полях; старые версии должны загружать нейтральное оформление.
- [ ] Исправить округлый анальный веер самки одновременно в координатах mesh и в alpha-mask текстуры; разделить его маску с брюшными плавниками и не менять мужской гонаподий.
- [ ] Сверить текущие UI-правки: ползунки в двух колонках, подписи и сравнение стандартов рядом, отдельная форма хвоста, английские строки, сохранение исходных гетерозиготных цветов без редактирования.
- [ ] Собрать wasm-версию и проверить в отдельном браузерном origin: доступность всех регуляторов, изменения формы/цветов и видимый силуэт обоих полов.
