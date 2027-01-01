// Each block has four separate tasks (English, Ukrainian, English, Ukrainian).
// All strings are authored for these fixtures. No accounts, contact details or historical data.
export const scenes = `
storage
Disk Utility|Local storage|Installed apps|Temporary files|System files|Offline maps|Media cache|Free space
Сховище|Очищення диска|Кеш оновлень|Ескізи|Тимчасові дані|Файли оптимізації|Мовні пакети|Вільно
Backup|Archive capacity|Game assets|Learning packs|Recovery files|Optional features|Sample data|Available
Пам’ять|Використання простору|Ігрові ресурси|Відеоефекти|Звукові пакети|Шрифти|Системний резерв|Доступно

controls
Accessibility|Mouse pointer|Pointer style|Size|Touch indicator|Text cursor|Show location|Magnifier
Параметри|Клавіатура|Залипання клавіш|Фільтрація|Звуковий сигнал|Екранна клавіатура|Мова вводу|Гарячі клавіші
Preferences|Playback|Gapless audio|Crossfade|Normalize volume|Streaming quality|Spatial audio|Auto play
Система|Живлення|Економія заряду|Режим роботи|Вимикати екран|Сон|Підсвічування|Додатково

editor
Photo Studio|Color correction|Exposure|Contrast|Highlights|Shadows|Saturation|Warmth
Редактор фото|Налаштування світла|Яскравість|Світлі ділянки|Тіні|Чіткість|Текстура|Різкість
Wallpaper Maker|Landscape layers|Foreground|Mountains|Midtones|Haze|Sky|Sunset
Полотно|Корекція кольору|Баланс білого|Відтінок|Насиченість|Світло|Чорний|Віньєтка

audio
Mixer|Studio output|Drums|Bass|Piano|Strings|Vocals|Master
Звукова панель|Гучність програм|Система|Браузер|Відео|Ігри|Програвач|Вихід
Equalizer|Acoustic preset|60 Hz|150 Hz|400 Hz|1 kHz|3 kHz|12 kHz
Монтаж|Зведення звуку|Ритм|Гітара|Ефекти|Голос|Атмосфера|Разом

code
Code Editor|layout.css|.panel {|  display: grid;|  gap: 16px;|  padding: 24px;|  background: #eef2ff;|}
Редактор коду|палiтра.json|{|  "paper": "white",|  "accent": "teal",|  "shade": 400,|  "contrast": true|}
Notebook|sequence.py|def squares(limit):|    for n in range(limit):|        yield n * n|values = list(squares(8))|print(values)|# 0 1 4 9 16 25 36 49
Розробка|таймер.ts|const seconds = 30;|let remaining = seconds;|function tick() {|  remaining -= 1;|}|setInterval(tick, 1000);

queue
Downloads|Language packs|English speech|Spanish grammar|French reading|German dictionary|Polish keyboard|Italian lessons
Завантаження|Карти для роботи офлайн|Європа|Азія|Африка|Океанія|Північна Америка|Південна Америка
Game Library|Update queue|Orbit Rally|Pixel Village|Ocean Builder|Rail Express|Garden Puzzle|Island Rescue
Центр оновлень|Пакети компонентів|Відтворення відео|Графічні ефекти|Системні значки|Звуки|Сумісність|Режим читання

calendar
Calendar|March 2027|Spring begins|Earth Hour|World Water Day|Clock change
Календар|Лютий 2027|День радіо|День рідної мови|День кіно|Зимовий фестиваль
Events|November 2027|Science Day|Open workshop|Public exhibition|Museum night
Події|Червень 2026|День океанів|Літнє сонцестояння|День музики|Фестиваль фарб

sheet
Spreadsheet|Inventory template|Paper|Binders|Pencils|Markers|Folders|Notebooks|Erasers|Clips
Таблиці|План посіву|Томати|Огірки|Морква|Квасоля|Цибуля|Салат|Редис|Гарбуз
Workbook|Warehouse example|Washers|Nuts|Bolts|Rivets|Nails|Brackets|Hooks|Screws
Електронна таблиця|Кошторис ремонту|Фарба|Пензлі|Стрічка|Клей|Плитка|Валики|Шпаклівка|Ґрунтовка

dialog
Print|Print preview|Destination|Save as PDF|Pages|All|Orientation|Portrait|More settings|Save
Експорт|Зберегти зображення|Формат|PNG|Розмір|Оригінал|Якість|Висока|Прозорий фон|Експортувати
Compress|Create archive|Format|ZIP|Compression|Fast|Split into volumes|Off|Include subfolders|Create
Документ|Параметри сторінки|Папір|A4|Орієнтація|Книжкова|Поля|Звичайні|Друк з обох боків|Застосувати

gallery
Backgrounds|Nature collection|Coastline|Valley|North Wind|Golden Hour|Glacier|Autumn Light
Галерея|Добірка краєвидів|Гори|Озеро|Вечір|Світанок|Туман|Степ
Themes|Desktop themes|Nordic Blue|Sea Breeze|Soft Light|High Contrast|Dawn|Cool Mist
Фототеки|Зразки ілюстрацій|Обрій|Відблиски|Синя затока|Ліс|Скелі|Захід сонця

monitor
Performance|Graphics processor|3D Rendering|Copy|Video Decode|Video Encode|Dedicated memory|Shared memory
Монітор ресурсів|Процесор|Ядро 1|Ядро 2|Ядро 3|Ядро 4|Частота|Потоки
Network Monitor|Bandwidth test|Download|Upload|Latency|Jitter|Packets received|Packets sent
Діагностика|Навантаження диска|Читання|Запис|Активний час|Черга|Час відгуку|Вільна пам’ять

launcher
App Center|Productivity tools|Quick Notes|Unit Converter|Whiteboard|Focus Clock|PDF Reader|Color Picker
Каталог програм|Для навчання|Геометрія|Словник|Періодична таблиця|Планетарій|Карти|Ментальна арифметика
Extensions|Installed add-ons|Reader Mode|Tab Groups|Page Capture|Dark Pages|Spell Check|Offline View
Застосунки|Інструменти системи|Годинник|Нотатки|Калькулятор|Диспетчер завдань|Провідник|Параметри

chat
Offline Assistant|What makes a rainbow?|Sunlight bends as it enters a drop of water. The colors separate because each wavelength bends by a different amount.|Refraction|Reflection|Visible spectrum
Довідка онлайн|Як очистити кеш браузера?|Відкрийте налаштування браузера. У розділі конфіденційності виберіть очищення даних і позначте кешовані файли.|Історія|Кеш|Файли cookie
Study Chat|How does a battery work?|A chemical reaction creates a voltage between two electrodes. A closed circuit lets current flow through a device.|Voltage|Electrodes|Current
Локальний помічник|Чому змінюються пори року?|Земна вісь нахилена. Під час руху навколо Сонця різні півкулі отримують різну кількість світла.|Нахил осі|Світловий день|Орбіта

search
Search|how do birds navigate|Bird navigation explained|Migration routes and magnetic fields|Why birds travel at night|Many species use the stars, the sun and the magnetic field to find their way.
Пошук|як працює компас|Компас і магнітні полюси|Як визначити напрямок на північ|Орієнтування на місцевості|Магнітна стрілка обертається вздовж силових ліній магнітного поля Землі.
Web Search|best way to store tea|Keep tea fresh at home|A guide to airtight containers|How long does tea last?|Store loose tea in a sealed container away from light, heat and strong smells.
Знайти|скільки планет у сонячній системі|Сонячна система|Вісім планет і їхні супутники|Чому змінилася класифікація планет|Чотири внутрішні планети мають тверду поверхню. Решта належать до планет-гігантів.

video
Watch|Exploring the deep ocean|Life below the waves|How coral grows|Inside a submarine|Ocean currents|The midnight zone
Відео|Звідки береться блискавка|Фізика грози|Небо перед бурею|Як виникає грім|Кольори хмар|Прогноз опадів
Stream|Mastering the chess opening|Center control|Endgame basics|The fastest checkmate|Five useful puzzles|Learn the Sicilian
Перегляд|Основи цифрового малювання|Світло і тінь|Палітра кольорів|Текстури пензлів|Перший ескіз|Закони перспективи

market
Outdoor Market|Hiking gear|Trail Pack|Summit Flask|Pocket Compass|Rain Shell|Travel Kit|Head Lamp
Крамниця|Кухонне приладдя|Чайник|Дошка|Ніж|Млинок|Термос|Мірна склянка
Office Supply|Desk accessories|Cable Clips|Desk Pad|Notebook Stand|Pen Cup|Wrist Rest|Paper Tray
Електроніка|Аксесуари|Клавіатура|Миша|Камера|Мікрофон|Навушники|Колонки

article
Science Weekly|The hidden world beneath the forest|A network of fungi connects roots underground.|A single handful of soil can contain a surprising variety of life. Tiny strands carry nutrients between the roots and the surrounding earth.|Life in the soil|Explore forest ecology
Світ природи|Як річки формують долини|Вода змінює поверхню Землі протягом тисячоліть.|Швидкість течії впливає на форму русла. На поворотах один берег поступово руйнується, а на іншому відкладається пісок.|Рух води|Дослідження рельєфу
Design Journal|The return of the printed map|A paper map makes it easy to see an entire region at once.|Choosing what to leave out is a central part of map design. A few colors and careful spacing can make complex routes much easier to follow.|Reading the landscape|More on typography
Подорожі|Карпати восени|Стежки на схилах змінюють колір упродовж жовтня.|У долинах ще зеленіють дерева, а вище в горах уже з’являється перший сніг. З оглядового майданчика видно смуги туману.|Сезонні зміни|Інші маршрути

stats
League Table|Football standings|North United|City Rovers|Harbor Club|Forest Athletic|Western Stars|Blue Valley|Coastal Town|Green Hill
Спорт|Турнірна таблиця|Соколи|Білі тигри|Блискавка|Вершина|Орбіта|Південний вітер|Маяк|Хвиля
Arcade Cup|Team rankings|Red Rockets|Silver Foxes|Ice Wolves|Cloud Riders|Neon Squad|Moon Base|Fire Storm|Space Crew
Суперліга|Результати сезону|Леви|Фортеця|Промінь|Крила|Темп|Дніпро|Карпати|Стріла

learning
Learn Online|Intro to astronomy|The night sky|Stars and galaxies|Light years|Black holes|Review quiz|What is a light year?
Освіта|Українська мова|Частини мови|Іменник|Прикметник|Дієслово|Перевірка знань|Які слова позначають дію?
Open Courses|Getting started with geometry|Angles|Triangles|Circles|Area and perimeter|Practice|How many sides does a triangle have?
Навчання|Знайомство з музикою|Ритм|Ноти|Інтервали|Мелодія|Тест|Що таке октава?

booking
Rail Tickets|Intercity departures|Central Station|Lakeside|Express|Regional|Direct|One change
Розклад|Автобуси на завтра|Львів|Ужгород|Експрес|Звичайний|Без пересадок|Одна пересадка
Ferry Guide|Public crossings|Old Harbor|East Pier|Fast ferry|Car ferry|Nonstop|Via island
Транспорт|Розклад електричок|Київ|Фастів|Швидкісний|Приміський|Прямий|Через станцію

forum
Community|How do I enable subtitles?|Open the playback menu and select captions.|The keyboard shortcut also works in full screen.|Playback|Accessibility
Форум|Як змінити розмір тексту?|Масштаб сторінки можна змінити в меню перегляду.|Для збільшення спробуйте комбінацію Ctrl і плюс.|Браузер|Інтерфейс
Questions|Can a spreadsheet sort by color?|Select a column and open the filter menu.|Choose the background color in the sort options.|Spreadsheets|Formatting
Питання|Чи працюють карти без мережі?|Завантажте потрібну область перед подорожжю.|Збережений район з’явиться в розділі офлайн-карт.|Навігація|Мапи

menu
Café|Breakfast menu|Granola Bowl|Avocado Toast|Fruit Salad|Oat Pancakes|Fresh Juice|Flat White
Пекарня|Свіжа випічка|Круасан|Булочка з маком|Вишневий пиріг|Житній хліб|Сирна слойка|Багет
Green Kitchen|Lunch specials|Garden Salad|Pumpkin Soup|Roasted Vegetables|Lentil Bowl|Herbal Tea|Lemon Tart
Кав’ярня|Гарячі напої|Американо|Лате|Капучино|Какао|Чорний чай|Матча

status
Service Health|System status|Website|API|Search|File storage|Notifications|Video processing
Стан сервісів|Доступність платформи|Головна сторінка|Пошук|Відтворення|Рекомендації|Підтримка|Завантаження
Cloud Status|Region overview|North Europe|Western Europe|East Asia|Central Canada|South America|Australia East
Моніторинг|Робота мережі|Магістраль|Вузли доступу|Система доменів|Вебпортал|Відеозв’язок|Трансляції

product
Bike Shop|City Cruiser|Frame|Aluminium|Wheel size|28 inches|Brakes|Hydraulic disc|Weight|12.8 kg
Товари для дому|Настільний вентилятор|Потужність|35 Вт|Швидкості|Три режими|Діаметр|30 см|Гарантія|24 місяці
Camera Store|Pocket Camera|Resolution|24 MP|Optical zoom|4x|Screen|3 inches|Video|3840 × 2160
Магазин техніки|Механічна клавіатура|Підключення|USB Type C|Кількість клавіш|87|Підсвітка|RGB|Вага|820 г

schedule
TV Guide|Evening schedule|Planet Earth|Science Today|Road Trip|Night Sky|World News|Ocean Life
Афіша|Кіно сьогодні|Далекий острів|Світло маяка|Сонячний день|Підводний світ|Таємниця лісу|Подорож додому
Festival|Main stage program|Opening Show|Acoustic Hour|Live Session|Dance Workshop|Sunset Concert|Light Show
Події міста|Програма вихідного дня|Ранкова руханка|Книжковий ярмарок|Екскурсія|Майстерня|Виставка|Концерт
`.trim().split('\n\n').flatMap((block,group)=>{
  const [layout,...cases]=block.split('\n')
  if(cases.length!==4) throw Error(layout)
  return cases.map((line,k)=>{
    const [brand,title,...items]=line.split('|')
    const web=group>12 || group===12 && (k===1||k===2)
    return {layout,brand,title,items,web,k,uk:k%2===1,dark:(k>=2)!==(group%2===0)}
  })
})
