use super::Origin;
use crate::Sex::{self, Dam, Sire};
use crate::lineage::{
    Strain::{self, *},
    TailForm,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Study {
    Gulfstream,
    CarpetSelection,
    SplitDelta,
    FlamencoDelta,
    PearlOnBodies,
    RedSpots,
    DorsalSpot,
    VarTail,
    SilverCross,
    MoscowCross,
    Standards,
    Colombia,
    Rotation,
    BlondArchive,
    BlueGrass,
    AustinDumbo,
    WorkshopCross12,
    WorkshopIvoryCross,
    WorkshopCross11,
    WorkshopCross15,
    WorkshopCross16,
    WorkshopCross7,
    WorkshopCross10,
    WorkshopDragonParentage,
    WorkshopCross1,
}

impl Study {
    pub const ALL: &'static [Self] = &[
        Self::Gulfstream,
        Self::BlueGrass,
        Self::AustinDumbo,
        Self::WorkshopCross1,
        Self::WorkshopCross12,
        Self::WorkshopIvoryCross,
        Self::WorkshopDragonParentage,
        Self::WorkshopCross7,
        Self::WorkshopCross10,
        Self::WorkshopCross11,
        Self::WorkshopCross16,
        Self::WorkshopCross15,
        Self::CarpetSelection,
        Self::SplitDelta,
        Self::FlamencoDelta,
        Self::PearlOnBodies,
        Self::RedSpots,
        Self::DorsalSpot,
        Self::VarTail,
        Self::SilverCross,
        Self::MoscowCross,
        Self::Standards,
        Self::Colombia,
        Self::Rotation,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Gulfstream => "Гольфстрим",
            Self::BlueGrass => "Селекция Голубой травы",
            Self::AustinDumbo => "Ауткросс Дамбо · от F1 к F2",
            Self::WorkshopCross12 => "Скрещивание №12 · отбор Сильверадо",
            Self::WorkshopCross1 => "C1 · Получёрная красная роза × красный Сильверадо",
            Self::WorkshopIvoryCross => "Мозаика айвори × металлическая змеиная кожа",
            Self::WorkshopCross11 => "C11 · Красный дракон × Vienna",
            Self::WorkshopCross15 => "C15 · Синий Сильверадо × El Tigre",
            Self::WorkshopCross16 => "C16 · Дочь C7 × Vienna",
            Self::WorkshopCross7 => "C7 · Жёлтый тигр × Saddleback",
            Self::WorkshopCross10 => "C10 · Сильверадо × C7",
            Self::WorkshopDragonParentage => "Кто отец? · Фиолетовый дракон",
            Self::CarpetSelection => "Ковровый веер",
            Self::SplitDelta => "Две синие ветви",
            Self::FlamencoDelta => "Танцор Фламенко",
            Self::PearlOnBodies => "Перламутр на трёх фонах",
            Self::RedSpots => "Малинка через дочь",
            Self::DorsalSpot => "Скрытое пятно maculatus",
            Self::VarTail => "Пёстрый хвост Var",
            Self::SilverCross => "Две серебряные линии",
            Self::MoscowCross => "Московская × Канада",
            Self::Standards => "Выставочный отбор",
            Self::Colombia => "Неизвестный отец",
            Self::Rotation => "Три семьи Духанова",
            Self::BlondArchive => "Семья из опыта blond",
        }
    }

    pub const fn task(self) -> &'static str {
        match self {
            Self::Gulfstream => {
                "Скрестите московскую синюю самку с перламутровым жёлтым самцом. Дочь первого поколения оставьте для пары с «Мальборо»."
            }
            Self::BlueGrass => {
                "Сравните три пары из ролика «Московские Гуппи». Получите голубое F1, проверьте расщепление в F2 и отберите производителей по рисунку и пропорциям."
            }
            Self::AustinDumbo => {
                "Скрестите рыб из двух линий Дамбо. Сравните у их потомков F1 грудные плавники и хвосты, затем выберите брата и сестру для получения F2."
            }
            Self::WorkshopCross12 => {
                "Получите F1 от тигровой Магнолии и синего Сильверадо. Сравните F2 с возвратной ветвью. Среди самцов сравните яркость синего, рисунок хвоста и тёмную область у его основания."
            }
            Self::WorkshopCross1 => {
                "Получите F1 и скрестите брата с сестрой. В F2 осмотрите самцов, сравните затемнение корпуса и оставьте выбранного самца в паре. С ним можно получить F3 или сделать возврат к линии красной розы."
            }
            Self::WorkshopIvoryCross => {
                "Получите F1 от самки пурпурной мозаики айвори и самца синей металлической змеиной кожи. Сравните рисунок хвоста и металлический блеск головы. Затем попробуйте обе возвратные пары."
            }
            Self::WorkshopCross11 => {
                "Получите F1 и верните дочь к самцу Vienna. Среди потомков первой возвратной пары сравните хвосты и попробуйте второй возврат к Vienna или скрещивание внутри этой ветви."
            }
            Self::WorkshopCross15 => {
                "Получите F1 от самки Сильверадо и самца El Tigre. Сравните зелёный отлив, форму и прозрачность хвоста, затем попробуйте F2 и оба направления возврата."
            }
            Self::WorkshopCross16 => {
                "Сначала получите C7 от самки жёлтого тигра и самца Saddleback. Выберите дочь C7 для пары с самцом Vienna. Сравните окраску и хвосты их потомков C16."
            }
            Self::WorkshopCross7 => {
                "Получите F1 и F2. Сравните хвосты и седловидную полосу, затем верните самца F1 к самке жёлтого тигра. Для сравнения можно также получить F3."
            }
            Self::WorkshopCross10 => {
                "Получите C7 или возьмите самца из уже записанного выводка C7 F1. Скрестите его с самкой Сильверадо. Сравните самцов C10 по синему отливу и рисунку корпуса."
            }
            Self::WorkshopDragonParentage => {
                "Выберите привозную самку и получите выводок от предыдущего спаривания. Сравните две версии отцовства в таблице Менделя, затем попробуйте отдельный выводок от нового самца."
            }
            Self::CarpetSelection => {
                "Сравните дочерей и сыновей от двух ковровых самок. Оставьте потомка с ковровым рисунком и раскрытым качественным хвостом и проверьте его потомство."
            }
            Self::SplitDelta => {
                "Получите потомство от Синего Топаза и Синей Платины. Оставьте сына и разведите две ветви возвратным скрещиванием с Зелёной Дельтой и Синей Платиной."
            }
            Self::FlamencoDelta => {
                "Скрестите самца Фламенко с самкой линии Зелёная дельта. Сравните хвосты потомков с двумя результатами в фотоатласе и оставьте понравившуюся рыбу."
            }
            Self::PearlOnBodies => {
                "Сравните лимонную, золотую и серую линии. Посмотрите, как та же перламутровая сетка выглядит на другом фоне у родителей и потомков."
            }
            Self::RedSpots => {
                "От самца с «малинкой» получите дочь. Скрестите её с исходным отцом и проверьте хвосты сыновей."
            }
            Self::DorsalSpot => {
                "Получите сына от светлой самки и пятнистого самца. Верните сына к светлой самке. Затем скрестите светлого сына без видимого пятна с самкой дикого фона."
            }
            Self::VarTail => {
                "Сравните прямое и обратное скрещивания дикой и пёстрой линий. Скрестите брата и сестру первого поколения и считайте рисунок отдельно у обоих полов."
            }
            Self::SilverCross => {
                "Скрестите двух серебряных производителей. Сравните четыре пары аллелей в карточках первого поколения и затем скрестите этих потомков."
            }
            Self::MoscowCross => {
                "Скрестите чёрного московского самца с получёрной белой самкой. Сравните генотипы фона у потомков с прогнозом для выбранной пары."
            }
            Self::Standards => {
                "Выберите производителей по контуру хвоста. Откройте осмотр малька и сравните его взрослые пропорции с одним из 13 выставочных эталонов."
            }
            Self::Colombia => {
                "Получите выводок от привозной оплодотворённой самки. Сравните запись о родителях при повторном помёте, контролируемой паре и групповом спаривании."
            }
            Self::Rotation => {
                "Отберите производителей в трёх семьях. Обменяйте только самцов по кругу A → B → C → A и сравните следующие выводки."
            }
            Self::BlondArchive => {
                "Выберите рыбу из перенесённой семьи blond и подберите ей партнёра из любой линии общего аквариума."
            }
        }
    }

    pub const fn evidence(self) -> &'static str {
        match self {
            Self::Gulfstream => {
                "В. В. Сторожев, «Генетика гуппи» № 1/2009, с. 11–12. Шесть снимков показывают родителей и полученную линию. Число и окрасы всех мальков неизвестны. Игра моделирует промежуточные окрасы."
            }
            Self::BlueGrass => {
                "«Московские Гуппи», 2:19–6:12. Для серой линии Grass автор описывает три класса по Asian Blau и приводит предполагаемую формулу с X-сцепленным Gra. Игра использует эту формулу для рисунка и моделирует промеры плавников и корпуса отдельно."
            }
            Self::AustinDumbo => {
                "Austin Guppies. Ауткросс — скрещивание рыб из разных линий. Самца Florida PM отобрали из потомства флоридской пары. Самка Asia PF была единственной дочерью из восьми мальков, рождённых после доставки азиатской самки."
            }
            Self::WorkshopCross12 => {
                "Guppy Workshop, выпуск №12. Автор сравнил F2 и потомство возвратного скрещивания и выбрал самцов для сохранения племенного материала. Игра использует визуальные приближения исходных линий."
            }
            Self::WorkshopCross1 => {
                "Guppy Workshop, скрещивание C1. Автор показал девять самцов F2 и отнёс четырёх к получёрным, включая два слабых случая. В игре таблица рассчитывает прогноз по условной схеме X(Hb) и Y(Sr)."
            }
            Self::WorkshopIvoryCross => {
                "Guppy Workshop. Автор решил скрестить две линии, когда у металлической змеиной кожи стали меньше выводки. В выпуске показаны родители, первое поколение и подбор возвратных пар."
            }
            Self::WorkshopCross11 | Self::WorkshopCross15 | Self::WorkshopCross16 => {
                "Guppy Workshop, выпуск №14. Кадры и наблюдения заводчика приведены для сравнения с игровыми линиями."
            }
            Self::WorkshopCross7 | Self::WorkshopCross10 => {
                "Guppy Workshop, выпуск №13. Автор сравнивает рыб C7 F2 и отбирает две группы самцов C10 F1."
            }
            Self::WorkshopDragonParentage => {
                "Guppy Workshop, выпуск №11. Красные хвосты ранней молоди вызвали вопрос об отце. Автор обсуждает синего самца из трио и возможность более раннего спаривания."
            }
            Self::CarpetSelection => {
                "Ф. М. Полканов, 1970, с. 184. Из шести самок одна дала только ковровых сыновей с узкими ломкими хвостами, другая — нужные веера и около половины ковровых. Форму и качество в игре задаёт количественная модель."
            }
            Self::SplitDelta => {
                "Томоко Янг, «Эксперименты по скрещиванию», фото 038–045. Известны направления скрещиваний и вид выбранных рыб. Генетика оформления этих линий в игре приближённая."
            }
            Self::FlamencoDelta => {
                "Томоко Янг, крест № 4, фотографии 015–018. Опубликованы два примера результата. Частоты рисунков не измерялись. Внешность игровых потомков рассчитана по учебной модели."
            }
            Self::PearlOnBodies => {
                "А. А. Зайцев, «Фоновый цвет гуппи», фото 22–24. Три самца с одним покровным рисунком на разных фонах. Передача этого оформления в игре условна."
            }
            Self::RedSpots => {
                "Ф. М. Полканов, 1970, с. 182–183. X-сцепленная модель по описанному семейному опыту. Малиновые отметины выражены у самцов. Автор не приводит численность выводков."
            }
            Self::DorsalSpot => {
                "Goodrich, Hine и Lesher, 1947. Y-фактор исследованной линии переходит от отца к сыну. На фоне blond плотное чёрное пятно спинного плавника подавлено."
            }
            Self::VarTail => {
                "Khoo и соавт., 1999. В одном направлении у восьми исходных пар все 162 сына и 168 дочерей F1 были пёстрыми. В F2 у самцов 181 с рисунком и 174 без, у самок 387 и 3. Рекомбинация Var в модели относится к этим линиям."
            }
            Self::SilverCross => {
                "Таблица В. В. Сторожева объединяет два гомозиготных генотипа под одним названием. Все F1 получат MM GG Ee Xx. Их видимый оттенок отдельно в таблице не указан."
            }
            Self::MoscowCross => {
                "Ролик с 9:49. Для самца дано HmHm(MMGgeexx), для самки — MMGgEexx. Прогноз фона предполагает независимое расхождение G и E. В выпуске ещё ждут потомства. Гипермеланизм самки неизвестен."
            }
            Self::Standards => {
                "«Стандарты гуппи», российская редакция с 2007 года. Численные ориентиры относятся к длине корпуса. Передача контуров и игровых количественных признаков приближённая."
            }
            Self::Colombia => {
                "«Генетика гуппи» № 2–3/2010, с. 5–8. В источнике от привозной самки получены пять мальков, отец неизвестен. Здесь исходный неучтённый отец смоделирован дикой линией."
            }
            Self::Rotation => {
                "Ю. Духанов, «Селекционная работа с породистыми линиями гуппи», схема 1. Схема определяет обмен самцами. Стартовые игровые линии подобраны для наглядности."
            }
            Self::BlondArchive => {
                "Родители, поколения и обе копии blond взяты из журнала учебного опыта. Для прочих признаков рыбам дан нейтральный облик дикого типа."
            }
        }
    }

    pub fn starting_pair(self) -> Option<[Origin; 2]> {
        if self == Self::BlondArchive {
            return None;
        }
        self.setups().first().map(|&(dam, sire, _)| [dam, sire])
    }

    pub(super) fn setups(self) -> Vec<(Origin, Origin, &'static str)> {
        use Origin::{Form, Stock};
        if self == Self::Standards {
            return vec![(Form(TailForm::Triangle), Form(TailForm::Fan), self.label())];
        }
        if self == Self::Colombia {
            return vec![(Origin::Imported, Stock(Wild), self.label())];
        }
        if self == Self::Rotation {
            return vec![
                (Stock(PearlLemon), Stock(PearlLemon), "Семья A"),
                (Stock(PearlGold), Stock(PearlGold), "Семья B"),
                (Stock(PearlGrey), Stock(PearlGrey), "Семья C"),
            ];
        }
        if self == Self::WorkshopDragonParentage {
            let blue = Stock(WorkshopDragonTrioBlue);
            return vec![
                (Origin::WorkshopDragonDamA, blue, "Фиолетовый дракон · самка A"),
                (Origin::WorkshopDragonDamB, blue, "Фиолетовый дракон · самка B"),
            ];
        }
        let (dam, sire) = match self {
            Self::Gulfstream => (MoscowBlue, YellowPearl),
            Self::BlueGrass => (BlueGrass, BlueGrass),
            Self::AustinDumbo => (DumboMosaic, Zeke(crate::lineage::ZekeLine::DumboPlatinumRedMosaic)),
            Self::WorkshopCross12 => (WorkshopMagnoliaTiger, WorkshopSilveradoBlue),
            Self::WorkshopCross1 => (WorkshopHalfBlackRedRose, WorkshopSilveradoRed),
            Self::WorkshopIvoryCross => (WorkshopIvoryPurpleMosaic, WorkshopBlueMetalSnakeskin),
            Self::WorkshopCross11 => (Zeke(crate::lineage::ZekeLine::RedDragon), WorkshopViennaRoundtail),
            Self::WorkshopCross15 => (WorkshopSilveradoBlue, WorkshopElTigre),
            Self::WorkshopCross7 | Self::WorkshopCross10 | Self::WorkshopCross16 => {
                (YellowTigerMosaicHalfmoon, WorkshopYellowSaddleback)
            }
            Self::CarpetSelection => (Carpet, BroadFan),
            Self::SplitDelta => (BlueTopaz, BluePlatinum),
            Self::FlamencoDelta => (GreenDelta, Flamenco),
            Self::PearlOnBodies => (PearlLemon, PearlGrey),
            Self::RedSpots => (MoscowVeil, Malinka),
            Self::DorsalSpot => (Blond, Maculatus),
            Self::VarTail => (Variegated, Wild),
            Self::SilverCross => (SilverA, SilverB),
            Self::MoscowCross => (HalfBlackWhite, MoscowBlack),
            _ => unreachable!(),
        };
        vec![(Stock(dam), Stock(sire), self.label())]
    }

    pub(super) fn additional(self) -> &'static [(Strain, Sex)] {
        match self {
            Self::Gulfstream => &[(Marlboro, Sire)],
            Self::BlueGrass => &[(RedGrass, Dam), (SmoothBlue, Dam), (RedGrass, Sire)],
            Self::CarpetSelection => &[(CarpetFixed, Dam)],
            Self::SplitDelta => &[(GreenDelta, Dam), (BluePlatinum, Dam)],
            Self::PearlOnBodies => &[(PearlGold, Dam), (PearlGrey, Dam)],
            Self::DorsalSpot => &[(Wild, Dam)],
            Self::VarTail => &[(Wild, Dam), (Variegated, Sire)],
            Self::WorkshopCross16 => &[(WorkshopViennaRoundtail, Sire)],
            Self::WorkshopCross10 => &[(WorkshopSilveradoBlue, Dam)],
            Self::WorkshopDragonParentage => &[(RedMosaic, Sire), (YellowTigerMosaicHalfmoon, Sire)],
            _ => &[],
        }
    }
}
