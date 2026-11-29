// Names, places and playback cues transcribed from the Moscow Guppies report.
// The class notes follow the video title cards where the published rules differ.
const wgcvOverall = [
  [1, "Xiaogui Ping", 1980],
  [2, "Rodrigo Ziviani", 1961],
  [3, "Paul Hotz", 1946],
  [4, "Isaías Manuel Pedroso da Silva", 1930],
  [5, "Evgen Belov", 1916],
  [6, "Ruslan Gapizov", 1900],
  [7, "Sirzul Guppy", 1885],
  [8, "Romulo Neto", 1868],
  [9, "Leandro Araujo", 1854],
  [10, "Brayden Loo", 1840],
];

const wgcvClasses = [
  [1, "Красная дельта", "Delta Tail · Red", [
    [1, "Leandro Araujo", 347], [2, "Rodrigo Ziviani", 367], [3, "Mateus Casagrande", 387],
  ]],
  [2, "Синяя дельта", "Delta Tail · Blue", [
    [1, "Sirzul Guppy", 411], [2, "Guilherme Frasson", 435], [3, "Rodrigo Ziviani", 459],
  ]],
  [4, "Фиолетовая дельта", "Delta Tail · Purple", [[1, "Isaías Manuel Pedroso da Silva", 483]]],
  [5, "Получёрная дельта · пастельная, белая и жёлтая", "Delta Tail · Half Black Pastel, White and Yellow", [
    [1, "Anderson Alen Vieira da Silva", 515], [2, "Elias Abdala", 535], [3, "Ruslan Gapizov", 555],
  ]],
  [6, "Получёрная синяя дельта", "Delta Tail · Half Black Blue", [[1, "Elias Abdala", 587]]],
  [7, "Получёрная красная дельта", "Delta Tail · Half Black Red", [[1, "Sirzul Guppy", 611]]],
  [9, "Чёрная дельта, включая чёрную московскую", "Delta Tail · Black, including Moscow Black", [
    [1, "Manassés Marchezi", 639], [2, "Rodrigo Ziviani", 665], [3, "Edvelson Rodrigues Pereira", 685],
  ]],
  [10, "Московская дельта · зелёная, фиолетовая и синяя", "Delta Tail · Moscow Green, Purple and Blue", [
    [1, "Rodrigo Ziviani", 730], [2, "Rodrigo Ziviani", 755], [3, "Ruslan Gapizov", 775],
  ]],
  [11, "Дельта · змеиная кожа, однотонные плавники", "Delta Tail · Snakeskin Solid", [
    [1, "Xiaogui Ping", 815], [2, "AMGuppy", 845], [3, "AMGuppy", 857],
  ]],
  [12, "Многоцветная дельта", "Delta Tail · Multicolor", [
    [1, "Rodrigo Ziviani", 887], [2, "Rodrigo Ziviani", 907], [3, "Victor Nagornov", 919],
  ]],
  [13, "Получёрная дельта · прочие окрасы", "Delta Tail · Half Black AOC", [[1, "Guilherme Frasson", 943]]],
  [14, "Дельта «Трава» · все окрасы", "Delta Tail · Grass, all colours", [
    [1, "Manassés Marchezi", 971], [2, "Manassés Marchezi", 995], [3, "Sabi Guppy Journey", 1015],
  ]],
  [15, "Дельта · прочие окрасы", "Delta Tail · AOC", [
    [1, "Paul Hotz", 1040], [2, "Paul Hotz", 1060], [3, "Edvelson Rodrigues Pereira", 1085],
  ]],
  [16, "Красный альбинос · дельта", "Delta Tail · Red Albino", [
    [1, "Evgen Belov", 1103], [2, "Sirzul Guppy", 1127], [3, "Evgen Belov", 1147],
  ]],
  [17, "Альбинос · дельта прочих окрасов", "Delta Tail · AOC Albino", [
    [1, "Sirzul Guppy", 1175], [2, "Handy Ku", 1203], [3, "Edvelson Rodrigues Pereira", 1227],
  ]],
  [21, "Двойной меч", "Double Sword Tail", [[1, "Paul Hotz", 1251], [2, "Marcius Caetano", 1279], [3, "Eric", 1295]]],
  [22, "Верхний меч", "Top Sword Tail", [[1, "Brayden Loo", 1315]]],
  [23, "Нижний меч", "Bottom Sword Tail", [
    [1, "Brayden Loo", 1343], [2, "Aditya Nanda Utama", 1367], [3, "Leandro Araujo", 1387],
  ]],
  [24, "Лирохвост", "Lyre Tail", [[1, "Xiaogui Ping", 1411]]],
  [25, "Металлическая змеиная кожа · Solid и Filigran", "Metal Snakeskin · Solid and Filigran", [
    [1, "Ruslan Gapizov", 1444], [2, "Rodrigo Ziviani", 1468],
  ]],
  [26, "Копьехвост", "Spear Tail", [[1, "Eric", 1491], [2, "Xiaogui Ping", 1507], [3, "Eric", 1523]]],
  [28, "Круглохвост", "Round Tail", [[1, null, 1543], [2, "Marcius Caetano", 1563], [3, "Brayden Loo", 1579]]],
  [29, "Длинноплавничные Ribbon", "Ribbon Long Fin", [[1, "Edvelson Rodrigues Pereira", 1615], [1, "Sirzul Guppy", 1635]]],
  [30, "Длинноплавничные Swallow", "Swallow Long Fin", [[1, "Xiaogui Ping", 1667]]],
  [31, "Полумесяц", "Half Moon Tail", [
    [1, "Romulo Neto", 1691], [2, "João Marcos Iadeia Couto", 1719], [3, "Manassés Marchezi", 1743],
  ]],
  [32, "Коронахвост", "Crown Tail", [
    [1, "Xiaogui Ping", 1775], [2, "A3 Fish / Agung Verdi", 1795], [3, "Xiaogui Ping", 1811],
  ]],
];

const wgcvEntrants = [
  [327, "Delta Tail Red · «Московские гуппи»", "Delta Tail Red · Moscow Guppies"],
  [706, "Малахит · Delta Tail Moscow · «Московские гуппи»", "Malachite · Delta Tail Moscow · Moscow Guppies"],
  [2019, "Дополнительные кадры участников", "Additional entries from the closing montage"],
];
