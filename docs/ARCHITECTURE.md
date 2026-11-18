# roh-cal 架構說明
給要改 roh-cal（v2）的工程師或 AI agent：動手前先讀這篇，再看 code。怎麼用見 [README](../README.md)，任務檔格式見 [task-file-format.md](task-file-format.md)。

## 跑起來
```sh
cargo run --release -- --sample                     # 用內建的範例任務檔打開（每次一份新的）
cargo test                                          # 全部 test
cargo fmt && cargo clippy --all-targets -- -D warnings
```

## 模組地圖
| 檔案 | 做什麼 | 畫畫面 |
| :- | :- | :- |
| `src/main.rs` | 讀命令列參數（`--theme` 只收內建的名字；`--sample` 先寫一份新的範例檔再打開，不能跟 `--tasks` 一起用）、讀任務檔和設定檔、開 / 關 TUI 和滑鼠；第一次開才播開場動畫（`first_run`：記號檔不在才播，並馬上寫下去；寫不進去的話下次再播一次；沒有 HOME 就不播，沒地方記），`--sample` 每次都播（`plays_intro`；記號檔照樣寫，用 `--sample` 第一次開之後，一般開不會又播）；設定頁「全部還原」（`R` `y`）刪掉記號檔（`App::splash_marker`），下次開又播 | |
| `src/sample.rs` | 內建的範例任務檔：`include_str!` 編譯時把 `src/sample.md` 放進程式，`cargo install` 裝的也有；故意寫得短，每一種寫法各一個（`Build API` 有 `owner:Sam` 和一行 body，示範欄位和詳細框；test 用的是另一個、大很多的 `testdata/tasks.md`）。`text(today)` 把每個 `YYYY-MM-DD` 整週整週地挪（`WEEK` = 範例當作「這週」的那個週一 → 今天這週的週一），星期幾不變；不存在的日期（`@2026-13-01`）照留。範例檔改寫時，「這週」要維持在 `WEEK` 那週 | |
| `src/app.rs` | 程式的狀態 `App`、主迴圈、按鍵和滑鼠（double click = 同一天或同一件事 0.5 秒內點兩下，`App::is_double_click`；事項要 double click 才打勾，點一下不會誤打勾）；對選到的那件事的鍵（`Space` `x` `/` `r` `e` `a` `A` `d` `v`，和調當天順序的 `K` `J`）事項欄、跳窗、任務頁、大月曆和週檢視的格子共用 `handle_item_key`，各自只寫自己特有的鍵（任務頁自己先接走 `J` `K`：在那裡是在檔案裡上下搬）；版型（`View`：`1` 版型 1、`2` 版型 2、`3` 任務頁、`4` 週檢視）；開著的跳窗、正在做的事（`Mode`，同時只有一種；`Mode::Detail` = 詳細框）；日曆清單的 `Enter`（右鍵點日曆一樣）「只看這個」先記下每個日曆的勾（`App::solo`，照路徑記），再按一次照路徑還原；跟 `Space` 一樣連裡面的日曆一起（`App::chosen_family`）；換版型（`App::set_view`）時記下離開的版型選到哪天、鍵盤在哪個框、跳窗選到第幾件（`App::left`）：版型 1、2 和週檢視共用選到的那天，但開著跳窗離開的版型回來時回到那天、跳窗照開（選到的那件、跳窗的捲動各版型自己記；鍵盤在 side menu 時不開跳窗，所以也不回那天）；選到的還是離開時那天也照原樣（事項欄選到同一件、捲動不動）；其他（第一次來、在別的版型選了別天）回主框、捲到選到的那天；`[` `]`、`t` 只捲現在這個版型（`App::scroll_to_month`），另一個版型的捲動留著 | |
| `src/tasks.rs` | 任務檔 parser：純文字 → `Item`（框是 `Mark`：`[ ]` / `[/]` 進行中 / `[x]`，存成 `Item::done`、`Item::in_progress`；那一行裡的 `key:value` 是欄位（`tasks::field` 判斷一個字算不算，`Item::fields` 照寫的順序、不算標題，`Item::owner` = 第一個 `owner`，`Item::order` = 第一個 `order` 的數字：那件事在當天排第幾，不是整數就沒有）；下面縮得比它深、不是 `- ` 開頭的行是它的 body（`Item::body`，`add_to_body`：每行拿掉第一行 body 的前導空白；中間的空行算、最後的不算；遇到不夠深的字、標題就結束）），和每一個標題（`HeadingLine`：第幾行、原本的字；日曆改名、刪除用；標題裡的 `type:holiday`、`archived:<日期>`、`short:<名字>` 不算名字，`Heading::holiday` / `archived` / `short`；同一個日曆有好幾個標題時短名大家共用第一個寫的，`share_short_names`） | |
| `src/test_utils.rs` | test 共用的小工具（只在跑 test 時編譯）：`press` 按一個鍵、`type_text` 在編輯框打字、`mouse` 送一個滑鼠動作、`mouse_event` 只做出滑鼠事件（交給 `App::handle_mouse`） | |
| `src/paths.rs` | 任務檔、設定檔、`--sample` 範例檔（cache，每次重寫）、開場動畫播過的記號檔（state：`splash-seen`，空的檔）的預設位置（XDG）；說明頁上檔案路徑的寫法（`shown`：跟著 symlink 找到真的檔、相對路徑變絕對、家目錄寫成 `~`、有沒有這個檔） | |
| `src/config.rs` | 設定檔 `config.toml` → `Settings`（`theme`、`cross_out_done`、`tab_bar`、`[calendar]`、`[month]` 的開關、`[calendar] first_day_of_week`（`FirstDayOfWeek`：只收 `sunday`、`monday`，預設 `sunday`；別的字跟型別錯一樣算錯誤）、`[calendar_list] width`、`[day_popup] by_calendar`、`[colors]`，`App::settings`）；沒寫的用預設值，名字打錯算錯誤；換 theme 走 `Settings::set_theme`。設定頁關掉時存回去（`save`：toml_edit，只寫在頁面上改過的那幾行，註解、在別處改的都留著；寫出來讀不進來就不寫） | |
| `src/edit.rs` | 改任務檔的純 function：檔案現在的內容 + 要改的那件 → 改好的內容；只動要改的地方（一行、刪除或改縮排或搬到別的日曆的那一塊、上下搬的兩塊、新增的那一行、當天順序變了的那幾行的 `order:N`：`set_orders`，沒有 `order:` 的插在優先度 / 日期前面，都沒有就放行尾、`^id` 前面），那一行在別處改過就回傳 `Changed` | |
| `src/files.rs` | 安全寫檔：先寫暫存檔再 rename（symlink 寫進真正的檔案） | |
| `src/external_editor.rs` | 任務頁、詳細框的 `o`：用使用者的編輯器打開任務檔（`$VISUAL` → `$EDITOR` → `vi`，跟 git 一樣的順序）。`command` 組指令（vi / vim / nvim / nano / emacs / micro / kak 才加 `+行號`，VS Code 這類會把它當檔名）；`open` 先把 terminal 還回去（滑鼠、raw mode、alternate screen 都關掉），編輯器關掉再拿回來、下一次整個重畫。按鍵只設 `App::open_editor` 和開在哪一行 `App::editor_line`（任務頁選到的那列、詳細框那件），真的開是在 `App::run`（只有主迴圈拿著 terminal）；改了什麼靠本來的自己重新載入 | |
| `src/clipboard.rs` | 把字放進系統剪貼簿（跳窗、說明頁放開拖曳時）：交給系統的剪貼簿指令（macOS `pbcopy`；其他 `wl-copy`（有 `$WAYLAND_DISPLAY` 才試）→ `xclip` → `xsel`，第一個跑得起來的，`commands`），不加 crate；在 tmux 裡也能用（tmux 預設擋掉程式送給終端的剪貼簿跳脫碼 OSC 52）；指令的輸出丟掉，不會蓋到畫面 | |
| `src/app/text_drag.rs` | 滑鼠拖曳選字共用的：`TextSpot` = 第幾段字的第幾個字（排序就是閱讀順序）、`TextDrag` = 按下時在哪個字（`anchor`）+ 按著移動到哪個字（`head`）；`TextDrag::range` 是頭到尾、兩端都算；`text_between` 取出拖過的字，一段一行。跳窗的標題（`App::day_drag`）、說明頁的路徑（`App::help_drag`）在用 | |
| `src/search.rs` | 模糊搜尋（像 fzy / fzf）：打的字照順序出現就算找到，中間可以隔別的字（`sf` 找得到 `Work > SFAP`）；比對交給 nucleo-matcher（Helix 編輯器用的那套），比較像的排前面，`Found::positions` 是對到的字在第幾個（畫面用來上色） | |
| `src/app/editor.rs` | 一行編輯框：`e` 編輯（下面的「日曆」欄寫它在的日曆；在 `#` 清單選了別的日曆 = `Target::Edit` 的 `calendar`，存檔時整塊（含子任務、筆記）搬到那個日曆最後面、變最外層，`edit::move_to_calendar`，`u` 一次退回）、`a` 新增（放進哪個日曆寫在下面的「日曆」欄；打 `#` 和日曆名字的一部分會跳出 `#` 清單（`HashList`，`search::search` 模糊比對每個日曆的整條路徑 `Work > SFAP`），打字時開、`Esc` / 移動游標 / 選定時關，選定 = 那個 `#` 字拿掉、`edit::Place::InCalendar` 換成它；那天沒有事時預設第一個不是假日的日曆）、`A` 新增子任務、日曆清單的 `a` 新增日曆（`A` = 加在選到的日曆裡面：`Target::AddCalendar` 的 `parent`，存成 `#` 多一個的標題、放在那個日曆最後一段的最後，`edit::add_calendar_in`；下面的「上層日曆」寫加到哪裡；新增日曆的編輯框打 `#` 也能選上層，`#` 清單第一個是「最外層」（`HashList::top`，路徑是空的），同一層不能同名照選到的上層重算）、`e` 日曆改名（同名的每一個標題都改，`#` 的層級不變；打 `#` 選了別的上層 = 整個搬過去：`edit::move_calendar` 把它每一段（標題到下一個一樣多或更少 `#` 的標題之前，含裡面的事和子日曆）拿出來、照新的上層調 `#` 的數量，接在上層最後一段的最後；清單不列自己、自己裡面的、和搬過去會超過 6 個 `#` 的）（`Target`）；直接打那一行的文字（tui-input）；版型 1、2 上，選取那天的事不顯示自己的日期（`Editor::day`：`edit::hide_day` 拿掉 `@日期`、時間留成 `@10:00`，存檔前 `edit::show_day` 補回去；跨多天的範圍照舊；開了沒改就存不寫檔）；`^id` 後面只打了優先度、日期、時間時，`edit::block_id_last` 把 `^id` 搬回行尾（`Editor::line`，每個畫面都一樣），`edit::check`（日曆是 `edit::check_calendar`：名字不能空、不能跟別的日曆一樣）即時檢查，有問題就存不了（`App::editor`） | |
| `src/ui/editor.rs` | 畫編輯框：主畫面正中間（跟「那天的事」跳窗一樣：side menu 右邊、最下面一列上面的那一塊，上下左右都置中）、左右各留 2 格、最寬 80 格（主畫面不到 30 格寬就整個寬）；放得下時框線和字之間上下各空一列、左右各空一格（`PADDING`：不到 30 格寬不空格、太矮不空列），框的高度跟著裡面的東西（`layout`）：打字那列、空一列，再來是讀到什麼，一欄一列、標籤在前、只列有的（`fields`：事項是標題、日期、優先度（用那個顏色）、每個 `key:value` 欄位（標籤就是 key）、日曆，子任務是上層事項；日曆是名字、類型（假日日曆才有）、封存（封存的才有，封存那天，跟事項的日期同一種寫法）、短名（標題有 `short:<名字>` 才有，`Heading::short`）、上層日曆；事項照寬鬆的讀法讀，日期寫錯也看得到其他欄；錯的地方自己一列紅字；標題空的時候留白、名字空的時候是灰色提示，按 Enter 存不了之後才有紅字，`Editor::tried`），空一列，最後是可以打什麼（`hints`：「語法：」（英文 `Syntax:`）後面每一樣是寫法（說明頁段落標題的藍，`help_section`）+ 標籤（灰，英文小寫），中間一條跟最下面一列一樣暗的 `|`（`ui::hint_separator`），標籤跟上面的欄位同一組字：事項 `@今天 日期 | @10:00 時間 | ! !! !!! 優先度 | #名字 日曆`，`! !! !!!` 各用自己的優先度顏色；日曆 `type:holiday 假日日曆 | archived:今天 封存 | short:名字 短名 | #名字 上層日曆`；沒有日曆可選時不寫 `#`；放不下就換行，接著排在第一樣下面）；上框只寫在做什麼（新增事項、編輯事項…），下框只寫 Enter / Esc；太矮就不空上下那列、下面的被切掉。打的字有 priority 就馬上用那個顏色（`Editor::priority`，還不能存也算），打的字裡的寫法（`@日期`、時間、`! !! !!!`、`#` 字）用斜體（`typed_spans`）；框外再清出一圈空白（`ui::clear_with_ring`，不蓋最下面的操作說明），不會跟周圍的字黏在一起。`#` 清單（`list_area`，畫面和滑鼠都用它）：在打的字正下方、左框對齊 `#`（超出右邊就往左移），寬度 = 最長的日曆或下框的按鍵，最多 8 個日曆、選到的跑到下面就捲；對到的字用 `focus` 色加粗，選到的那列墊 `selection` 底色 | ✓ |
| `src/app/help.rs` | 說明頁（`?`）開著時的按鍵和滑鼠：`Tab` 換精簡版 / 完整版，再按 `?` 從精簡版換到完整版、完整版再按就關（按三次 = 精簡、完整、關）、放不下時上下捲、點框外關掉（`App::help`）；最上面的路徑可以拖曳選字（跟跳窗一樣：按在路徑上才開始、拖到沒有路徑的列不變、拖出框外算最近的那列、放開複製、按鍵或下一次按下就清掉，`App::help_drag`）：`help_files` = 列出來的檔（任務檔、設定檔，沒有路徑的不列；`TextSpot::item` 照這個數），複製的是畫面上的寫法（`paths::shown`，家目錄是 `~`），一個檔一行，畫面上換行的路徑還是一行，「還沒建立」不算 | |
| `src/ui/help.rs` | 畫說明頁：畫面正中間；最上面是「檔案」（任務檔、設定檔的路徑，精簡版、完整版都有；還沒有的檔寫「還沒建立」；框的寬度照按鍵算（`layout`），路徑比按鍵寬就換行：在 `/` 後面斷、下一行對齊路徑開頭（`wrap_path`），「還沒建立」黏在檔名後面一起換；`files` 同時記下路徑每個字在第幾行第幾格（`PathCell`），`text_at` 把滑鼠位置換成 `TextSpot`（同一行在路徑左邊 / 右邊 = 那行第一個 / 最後一個字；捲動照 `Help::scroll` 算），拖過的字墊 `text_selection` 底色、字用 `text` 色（跟跳窗一樣）；兩個 `/` 之間的一段比按鍵還寬時，框只加寬到放得下那一段（最多到螢幕寬，再不夠才在字中間斷）；沒有路徑的那一行不列，test 的 `App` 兩個都沒有，所以整塊不見），下面是按鍵：左右兩欄、各欄自己往下排（太窄排成一欄、太矮可以捲）。精簡版只列鍵盤在的地方（`App::focus`）能用的段落：那個地方專用的在左邊、哪裡都能用的（畫面、系統）在右邊，上框寫在哪裡；完整版全部列，這裡用不到的段落變灰。內容在 `texts.rs` 的 `help`（`HelpPage::short` 精簡版的段落、`left` / `right` 完整版的兩欄；每段的 `places` = 在哪裡能用，空的 = 哪裡都能用） | ✓ |
| `src/app/settings.rs` | 設定頁（`,`）：設定檔的設定一列一列（`Row`、`rows()`，名字 = 設定檔的名字；`theme` 那列照 `theme::BUILTIN` 的順序換，顏色那幾列在 theme 的色票裡換、`[colors]` 只記跟 theme 不一樣的）、每個設定改得到哪裡（`Row::places`：版型、日曆清單、那天的事跳窗；顏色也算：週數、跨年粗線只有月曆用得到，選取的括號只有版型 1，格線、跨多天的條只有大月曆，`checked` 只有日曆清單和跳窗的開關），那些地方現在都不在畫面上就變暗（`Row::applies_here`、`App::on_screen`：日曆清單收起來、跳窗沒開都算不在）、選列、改值、還原（`App::settings_page`）；改的是 `App::settings`，`App::apply_theme` 換顏色，畫面馬上跟著變 | |
| `src/app/picker.rs` | 自訂顏色（設定頁的顏色那列按 `e`）：`Picker` 記著紅綠藍、選到哪個、打到一半的色碼、打開前 `[colors]` 那一行（`Esc` 放回去）；每改一次就寫進 `App::settings` 再 `apply_theme`，畫面馬上跟著變；跟 theme 原本的顏色一樣就不記在 `[colors]`。狀態放在 `Mode::Settings` 裡（只有設定頁開著時才有） | |
| `src/ui/picker.rs` | 畫自訂顏色的框：疊在畫面正中間，顏色本身（墊底色的空白格）+ 色碼、紅綠藍各一條（每一格 = 那個值的顏色，`|` 是現在的位置；都只用空白墊底色，沒用 `█` 這種 A 寬度的字），滑鼠點到哪一條、哪個值（`at`） | ✓ |
| `src/ui/settings.rs` | 畫設定頁：畫面正中間，照設定檔的表分段（段落之間不空行、框裡上下不留白，80 × 24 放得下），顏色前面有色塊；框的寬度 = 設定那幾列、說明、下框的按鍵裡最寬的，說明和按鍵的字要寫得比設定那幾列短，框才不會被撐寬；`[colors]` 一次最多列 10 個顏色（`COLOR_ROWS`），選到下面的顏色時那一段自己捲（`SettingsPage::colors_top`，旁邊的右框線有捲軸）；整頁放不下時再捲到選到的那列（`SettingsPage::top`），下面一行說明選到的那一列；目前的版型用不到的設定（例：版型 1 的 `[month]`）字變暗，選到它時說明下面再一行寫它在哪幾個版型用得到 | ✓ |
| `src/app/cells.rs` | 大月曆、週檢視的格子裡選事（`Focus::Cell`）：月曆上 `Tab` 進到選到那天的事（`enter_cells`；那天沒事就找下一個有事的天，再沒有就前一個；格子矮到列不出事（大月曆只剩點點、週檢視框裡沒有行，`ui::cells_show_items`）就不進去；大月曆被滾輪捲走時捲回選到的那天），`cell_index` 是 `App::cell_items()`（`ui::cell_items`，格子列出來的順序：週檢視照 `items_on`，大月曆照格子由上往下、跨日的條在前，`month::cell_items`）裡第幾件；`j` `k` 一件一件、過了那天最後一件就到下一個有事的天（`day_with_items`，看 `is_shown` 的事，跨日的每天都算），`h` `l` 前 / 後一個有事的天的第一件；其他鍵是事項的鍵（`handle_item_key`，跟事項欄、跳窗共用）。寫檔後（`choose_cell_line`：改期的跟到新的那天）、刪掉、藏起來（`keep_cell_choice`：沒事了回月曆）都留著一個選擇；換版型、叫出 side menu 再收起來都回到同一件（大月曆和週檢視一天的事排法不同，所以選的時候順便記行號 `App::cell_line`，換回來照行號找，`keep_cell_line`） | |
| `src/app/day.rs` | 「那天的事」跳窗（版型 1、2 都有）：月曆上 `Enter` 或 double click（同一天 0.5 秒內點兩下，`App::click_calendar_day`）打開（`Focus::Day`，選到第幾件記在 `App::day_index`，順序 = `App::day_items`：`App::day_entries` 拿掉不在那天的上層。`day_entries` 把 `items_on(selected)` 排成樹：每件連同它的上層（`with_parents`，最外層在前）排成一串，一家人排在家裡最早那件的位置（`items_on` 的順序），上層的那串是子任務那串的開頭，所以排在它們前面；不在那天的上層（別天、沒日期、被「隱藏做完的」藏起來）也列出來（`DayEntry::on_day` = false），讓人看得出子任務是誰的；`[day_popup] by_calendar` 開著時再照日曆分組（一家人一定在同一個日曆；看它自己的日曆，不是只看最外層），日曆照日曆清單的順序（外層排在它裡面的日曆前面，跟任務頁一樣）、沒在日曆裡的排最前面，組內順序不變）；按鍵跟版型 1 右邊一樣，多一個 `c`（點下框右邊的開關也一樣，`App::toggle_by_calendar`）切換照不照日曆分組、馬上存進設定檔（`App::save_switch`，跟「隱藏做完的」共用），選到的那件照行號選回來；寫檔走同一套（`chosen_item()` 回傳跳窗選到的那件），寫完 `keep_day_choice` / `choose_day_line` 調整選的位置，那天沒事了跳窗照開（沒有事的那天也打得開）；`h` `l`（`←` `→`）換前一天 / 後一天（`step_day`：月曆選到的天跟著動，跳窗照開、選第一件），點上框日期兩邊的 `‹` `›` 也是（`ui::day_arrow_at`，各含旁邊那格空白、一次 2 格好點）；`t` 換到今天、跳窗照開；滑鼠拖曳選字：按下時記住按在標題的哪個字（`TextDrag::anchor`，`TextSpot` = 第幾件的第幾個字，`app/text_drag.rs`），按著移動時記住現在在哪個字（`drag_day`，移到標題（日曆名字、不在那天的上層）、空白列上不變，拖出框外算最近的那列），`day_selection` 是頭到尾兩端都算（`TextDrag::range`）；按任何鍵、下一次按下滑鼠、重新讀任務檔就清掉（`App::day_drag`）；拖過之後不算 double click（`last_click` 清掉）；放開（`release_day`）就把拖過的字（`day_selected_text`：每件取它那段標題（`text_drag::text_between`），一件一行，跳窗裡換行的標題還是一行）放進 `to_copy`，主迴圈 `copy_out` 交給 `clipboard::copy`，右下角提示幾個字或失敗（`App::toast`，`Toast`，2 秒後 `end_finished_toast` 拿掉；有提示時主迴圈最多等到它該消失） | |
| `src/ui/day.rs` | 畫跳窗：疊在主畫面（大月曆，或版型 1 的月曆 + 事項）正中間（那天沒有事時只有一列 `muted` 灰的「沒有事」，`pieces`）（最寬到左右各留 2 格，`SIDE_MARGIN`，跟編輯框一樣；主畫面不到 30 格寬就整個寬），一件一列（`popup_line`：最前面是 `ui::item_marker`（跟任務頁共用），任務是勾選框 `ui::check_box`（做完 ✓），行程是 `∙`，顏色跟時間一樣 `planner::secondary_color`；只有跨多天的事寫日期範圍，單日的不寫，上框已經寫了是哪天；時間、標題、顏色跟版型 1 共用 `planner::time_and_title`、`planner::item_color`；選到的那件只墊底色，沒有 `[10/17]` 括號；標題放不下就用任務頁的 `wrap` 換行，接著時間後面往下排，比勾選框內縮，看得出是同一件；`App::day_top` 算的是行），放得下時框線和事之間上下各空一列、左右各空一格（`PADDING`，上下 / 左右分開看；事太多放不下就不空列），框外再清出一圈空白（`ui::clear_with_ring`，只到大月曆的邊），放不下就捲（跑出框外才捲，記在 `App::day_top`）、右框線上有捲軸；照日曆分組時（`[day_popup] by_calendar`，預設開）日曆排成樹，跟任務頁一樣：每個日曆的第一件上面多一列日曆名字，還沒列過的外層日曆也各一列（`heading_line`，每深一層多縮 2 格，`label` 色；點了沒反應；`pieces` 記著上一列的日曆路徑，只補不一樣的那幾層），事比它的日曆再縮 2 格；子任務每一層再多縮 2 格（`indent`，用 `Item::depth`），不在那天的上層只寫標題（`parent_line`，`muted` 灰、沒有勾選框，字從勾選框那格開始；太長照樣換行；點了沒反應、`j` `k` 跳過）；畫面由上到下切成一段一段（`Piece`：一件事的幾行，或一段標題：日曆名字、不在那天的上層），捲動、滑鼠都照它算，選到一件時緊貼在它上面的標題放得下就一起捲進來；不分組時每一行最前面多一欄日曆（`tag_column`：那天的事裡最寬的 `ui::calendar_tag`，最多 8 格，都沒有就不畫這一欄；`tag_span`：自己的日曆有短名就寫短名、沒有才寫最外層日曆（一樣切在 8 格），補空白到欄寬，顏色跟時間一樣 `planner::secondary_color`；沒在日曆裡、假日日曆的那格空白；欄在縮排和勾選框前面，所以最外層的勾選框上下對齊、子任務照樣往內縮；不在那天的上層那格也空白；換行的標題照樣對齊標題開頭；框的寬度把它算進去）；下框右邊是分組的開關（`switch_line`：`✓ 照日曆分組`，跟日曆清單的開關一樣，✓ `checked` 色、◌ 灰；滑鼠範圍 `switch_area`）；每一行記著標題的每個字在第幾格（`TitleCell`，`title_cells` 把 `wrap` 切好的行對回標題的第幾個字：`wrap` 只會拿掉斷行處的空白，跳過就對得上；🚧 不算標題的字），`text_at` 把滑鼠位置換成 `TextSpot`（同一行在標題左邊 / 右邊 = 那行第一個 / 最後一個字），拖過的字墊 `text_selection` 底色、字一律用 `text` 色（`!!!` 的紅疊在藍底上看不清楚；`text_selection` 是每套 theme 的藍和背景 4:6 混，比選取列的 `selection` 亮，疊在選到的那件上也看得出來，test 檢查每套都跟 `selection` 不一樣）；`item_at`、`text_at` 共用 `piece_at` 找第幾行是哪一塊；不分組時下框左邊寫選到那件的完整路徑（分組時上面的日曆標題已經看得到，不寫）（`ui::calendar_path`，任務頁日曆標題的 `label` 色；框線畫完再自己畫上去，太長就切掉、跟開關之間留一格框線；用 `Span` 上色，用 `Line` 的 style 會把後面的框線也染色）；上框右邊寫那天的任務「未完成 N / 已完成 M」（`top_titles`，數字是 `App::day_counts`：有勾的日曆裡蓋到那天的任務，行程不算，進行中算未完成，被「隱藏做完的」藏起來的也算；未完成照剩幾成用優先度的紅橘黃 `open_color`，已完成一律 `today` 的綠），框的寬度也要放得下上框的日期和數字 | ✓ |
| `src/ui/confirm.rs` | 確認框：打勾（沒做完的任務按 `Space` / `x` 或雙擊）、刪除事項、日曆，設定頁 `R` 全部還原之前問一次（設定頁的是 `SettingsPage::confirm_reset`，框蓋在設定頁上面；`confirm::question` 照 `App::mode` 決定問什麼，字在 `texts.rs` 的 `Confirm`），畫面正中間、蓋在所有東西上面（像 yazi）：上框是問題（`notice` 色、置中），裡面空一列、要刪的東西（`text` 色，太長用任務頁的 `wrap` 換行）、底下一列灰的「和底下 2 件子任務」、空一列、一條框線色的橫線、兩個按鈕 `[Y] 刪除` `(N) 取消`（各在一半的正中間；`[Y]` 是說明頁按鍵的顏色）；裡面寬 30～50 格（`MIN_WIDTH`、`MAX_WIDTH`），離螢幕左右至少 2 格。滑鼠（`App::handle_confirm_mouse`）：點 `[Y]` = 按 `y`、點 `(N)` 或框外 = 取消，按鈕前後各多算一格空白（`button_areas`，畫和點共用），點框裡其他地方不做事；滾輪照舊 = 取消 | ✓ |
| `src/app/detail.rs` | 詳細框（`v`）：`Detail` 記那件事的行號和那一行原本的字（`App::detail` 兩個都對得上才算那件）、捲到哪；`j` `k` 捲（不超過最後一行，`ui::detail_max_scroll`；螢幕變大後從畫面上實際捲到的那一行算起）、`e` 關掉並編輯那件（`App::edit_item`，選到的不變）、`o` 關掉並用使用者的編輯器開在那件的那一行（`App::editor_line` = 它的行號，跟任務頁的 `o` 同一條路）、`Esc` `q` `v` `Enter` 關掉，其他鍵不做事（底下的畫面收不到）；滑鼠（`handle_detail_mouse`）：滾輪捲（滑鼠在哪都一樣）、左鍵點框外關掉（`ui::detail_contains`，框線也算框裡），其他（點框裡、右鍵）不做事；右鍵點一件事 = 選到它再開詳細框（`App::handle_normal_mouse` 的右鍵：事項欄 `Click::Item`、任務頁 `Click::TaskRow`（不是點在 `▸` 上，`App::choose_task_row`）、格子 `Click::CellItem`（`App::right_click_cell_item`）；跳窗開著時 `App::right_click_day`：點在跳窗裡的事才開；點跳窗外只有 side menu 的日曆照舊（只看那個日曆，鍵盤到 side menu、跳窗關掉），其他地方不做事、跳窗不關）；開的時候放掉跳窗裡拖曳選的字（`day_drag`），不然點框外關掉、放開按鍵時會再複製一次；在別處改檔時照樣重新載入（`refresh_tasks` 不算忙）：行號跟著 `edit::line_map` 搬（`remap_detail`），搬不到（一次改了好幾段）就找「那一行一字不差」的那一件，剛好一件才算（`find_detail_item`）；找不到（刪了、那一行在別處改了）或不只一件就關掉，不會顯示成別件、也不會留一個看不到卻吃掉按鍵的框 | |
| `src/ui/detail.rs` | 畫詳細框：整個畫面正中間、蓋在所有東西上面（`ui::clear_with_ring`），寬 84 格（最多到離螢幕左右各 2 格），高度跟著內容（最多到離上下各 2 列，放不下就捲、右框線有捲軸）；框裡上下各空一列、左右各空 2 格；上框寫它在哪個日曆（`ui::calendar_path`，`label` 色，不在日曆裡就不寫），下框右邊是按鍵；內容（`lines`）：標題（`title_span`，顏色跟清單一樣 `planner::item_color`，太長換行）、日期（`texts.when`，`muted`）+ 優先度（`!!`，它的顏色），再來欄位（一個一列，key `muted`、補空白到最長的 key 再 2 格，value `text` 色，太長在 value 那欄換行）、body（`text` 色，太長換行，空行照留；body 用 tab 縮排時，行裡多的 tab 畫成 4 格），每段前面空一列、沒有的段落不畫；欄位和 body 都沒有時一列 `muted` 的「沒有內容」 | ✓ |
| `src/app/moving.rs` | 改期（`r`）：月曆就是選日期的地方；選取的日期移了幾天，那件事就搬幾天（`App::moving`） | |
| `src/app/tasks.rs` | 任務頁（`3`）的每一列（`TaskRow`：標題 / 一件事；照檔案順序列出每一個有勾的日曆的標題，沒有事的、事全部被「隱藏做完的」藏起來的也列；「隱藏做完的」在這裡用自己的規則 `App::listed`：做完的事底下還有沒做完的就留著（灰、劃掉），不然沒做完的那件在樹裡沒有位置；過去的行程（最後一天在今天之前，沒日期的不算）不管開關一律不列，底下有沒做完的任務一樣留著（灰）；月曆、事項欄、跳窗只藏做完的那一件（`App::hidden_as_done`），底下沒做完的照樣列；日曆像 side menu 一樣排成樹：它外面幾層的日曆沒在正上方列過就先列標題，例：`# Work` 底下只有 `## SFAP`，`Work` 照樣有一列；`App::headings` 是空的（test 只給事）時，事換日曆才列標題；標題列記著自己那行標題的行號 `TaskRow::Heading::line`，游標（`App::tasks_line`）也能停在上面，`a` 就加在那個日曆最後面（`App::tasks_chosen_calendar`），其他對事的鍵不做事）、`j` `k` `l` `h` `=` `-`、`Shift+→` `Shift+←` 整棵子樹展開 / 收合（右鍵點 `▸` 也是，`App::right_click_task`）；日曆也能收合：收起來的日曆記路徑在 `App::collapsed`（不存檔），在它裡面的標題和事都不列（`Calendars::hides`），裡面沒有東西的日曆不能收（`App::filled_calendars`）；標題列記著自己的路徑、能不能收、收了沒（`TaskRow::Heading` 的 `path` `children` `collapsed`），`l` `h` `Shift+→` `Shift+←` `=` `-`、點 `▸` 對標題列也有用；寫完檔選到的事若在收起來的日曆裡，那個日曆和它外面幾層會打開（`App::choose_task_line`）、`gg` `G` 第一件 / 最後一件（跟日曆清單一樣，`App::pending_g` 等第二個 `g`）、`[` `]` 跳到上一個 / 下一個日曆的標題列（只算自己有一行標題的，跟 `j` `k` 選得到的一樣）、縮排 `L` `H`、上下搬 `J` `K`；選到的那件記檔案的第幾行（`App::tasks_line`），展開的記在 `App::expanded` | |
| `src/ui/tasks.rs` | 畫任務頁：表頭（右邊寫有幾處寫錯）、樹狀的每一列（標題照它在幾層日曆裡面縮排，每層 2 格，名字前面是 `▾`（收起來是 `▸`，後面接裡面有幾件：它和子日曆最外層的事，有沒有日期都算，`App::calendar_item_count`；裡面沒東西的日曆是空白）；事在自己日曆的標題底下再縮一層（`▸` 跟標題的名字對齊），再加上自己是第幾層子任務，`levels`；再來是 `ui::item_marker`（任務 `◌` / `✓`，行程 `∙`，跟跳窗共用；進行中也是 `◌`，標題前面有 🚧）；右邊日期、時間各一欄、上下對齊，寫錯的那一行紅字；標題太長就換行：`wrap` 在空白、中文字之間斷，`layout_rows` 算每一列佔幾行）、最下面選到的那一行原本的文字或哪裡寫錯（`App::warnings`）；捲到哪記在 `App::tasks_top`（算的是行，不是第幾件；選到的那件整件都要看得到） | ✓ |
| `src/app/write.rs` | 寫任務檔的流程：先重讀、改、寫（打勾 `Space` 先跳確認框：只有沒做完的任務（進行中也算）才問（`ask_check`，`Mode::ConfirmCheck`），再按 `Space` / `x`（像 `dd`）或 `y` 才打勾（`answer_check`）；滑鼠雙擊也走 `ask_check`；做完的取消打勾不問；打勾和進行中 `/` 走同一條路 `change_chosen_box`，只差換框的 function：`edit::toggle` / `edit::toggle_progress`；換完框那件可能在那天換位置（進行中排最前面），`App::keep_chosen_line` 照行號把它選回來，藏起來了（隱藏做完的）就留在原位置 = 下一件；在別處改過、重新載入時（`take_change_from_elsewhere`）也一樣，行號先用 `edit::line_map` 換成新檔案的；日曆清單的 `L` `H` 調整階層也在這：`edit::shift_calendar` 改 `#` 的數量，改名、移動後 `App::carry_checked` 讓勾選狀態跟著新的路徑（這次寫檔封存了或取消封存的除外：跟 `z` 一樣照一開始的，改名框打 / 拿掉 `archived:<日期>`、搬進 / 搬出封存的日曆都算）；`z` 封存 / 取消封存（`App::toggle_archived`）：封存 = 每個同名標題最後加 ` archived:<今天>`，取消 = 拿掉它外層（或自己）最外面那個封存日曆標題上的 `archived:<日期>`（連前面的空白，`edit::set_archived`），所以跟著外層一起封存的會一起回來；寫完照路徑選回它（`App::set_items`）；`d` 刪除日曆也在這：先跳確認框問（`ui/confirm.rs`），再按 `d`（`dd`）或 `y` 才刪，`Mode::ConfirmDeleteCalendar`；刪除事項也一樣，`Mode::ConfirmDelete`；刪掉同名的每一個標題到下一個標題之前的每一行，`edit::delete_calendar`）；`K` / `J` 調當天順序也在這（`App::move_in_day`）：那天列出來、有 `order:N` 的事照畫面順序排成一串（`items_on`；事項欄的「那天」是那一行列在哪天，跳窗和格子是選到的那天），選到的那件在裡面往前 / 往後換一格，沒編號的按 `K` 接在最後、最後一個按 `J` 拿掉編號，然後整串重新編成 1、2、3…，只改數字變了的那幾行，一次寫完（`edit::set_orders`，`u` 一次退回）；寫完照行號選回那件；被「隱藏做完的」藏起來的不在那一串裡、編號不動；在別處改過就重新載入；結果放在 `App::notice`（最下面一列）。沒在寫的時候在別處改的也會載入（`refresh_tasks`，主迴圈每一輪叫它；不提示；編輯框、改期、問要不要打勾 / 刪的時候先等，關掉再載入）：`App::tasks_text` 記著畫面上是哪個內容（剛打開、roh-cal 自己寫、復原、重新載入時更新），檔案的修改時間變了才讀，讀到的跟它不一樣才算別處改的。改的是 `App::chosen_item()`（右邊、任務頁或版型 2 跳窗選到的那件）；寫完用 `edit::line_map` 把畫面記著的行號（任務頁選到的、展開的）搬到新的行號（上下搬照 `edit::Swap` 換了哪兩塊搬，復原時反過來） | |
| `src/calendar.rs` | 日期計算：一個月有哪幾週、第幾週、週數欄寫什麼（`week_label`：`[calendar] relative_weeks` 時寫跟選取那週差幾週）；一週從星期幾開始是參數（`first`，畫面從 `App::first_day_of_week` 拿），月曆的欄照 `weekdays(first)` 排，週末（星期六、日）的顏色看真的星期幾（`is_weekend`），不看第幾欄 | |
| `src/texts.rs` | 畫面上的字（英文 / 繁中） | |
| `src/theme.rs` | 顏色：每個角色配一個顏色（`Theme`，角色名 = `ROLES`）；一套 theme 是一個 TOML 檔（`[palette]` 色票 + `[roles]` 每個角色用哪個），內建的在 `themes/`、用 `include_str!` 編進執行檔；`Theme::build` = theme + 設定檔 `[colors]` 蓋掉的顏色；`background` 角色是 theme 配的背景色（rcal 不畫背景，只拿來跟 `selection` 混出分頁列的底色），`theme::mix` 把兩個顏色照比例混（開場動畫和分頁列共用；有一邊不是 RGB 時，過一半才換成第二個）；`Theme::dimmed` = 用不到的東西（設定頁的列、說明頁的段落）變暗的樣式：`other_month` 的顏色，是 `reset` 時改用 terminal 自己的 faint 字（SGR 2；terminal 那套只有 16 色，沒辦法把字和背景混一半） | |
| `themes/` | 內建的 theme 檔：`catppuccin-mocha`、`gruvbox-dark`、`tokyo-night`、`dracula`、`nord-bright`（預設，`theme::DEFAULT`；Nord 每個顏色亮一點、鮮一點，色相不變；從背景混出來的照同樣比例重算）、`one-dark`、`rose-pine`、`terminal`（只用 terminal 的 16 色）；每套都寫了它配的背景色 `background`（`terminal` 那套不知道底下是什麼顏色，寫 `reset`：分頁列就用原本的 `selection`）；加一套 = 加一個檔 + `theme::BUILTIN` 加一筆（`--help`、設定頁跟著有；README 的清單、test 的抽查要自己加） | |
| `src/ui.rs` | 把畫面切成最上面的分頁列（`tabs.rs`）、side menu（terminal 至少 120 格寬才有；不夠寬時鍵盤在 side menu = 蓋在主畫面左邊，`side_overlay`）、月曆、事項、下面的操作說明（每組鍵中間一條 `line` 色的 `|`，比字暗：`texts.rs` 的字照樣用兩個空格分組，畫的時候 `hint_spans` 照兩個空格切開、插 `hint_separator`；跳窗下框的按鍵提示（說明頁、編輯框和它的 `#` 清單、設定頁、選顏色）也一樣，用 `border_hints`（兩邊各空一格），照提示寬度撐開的框也照這一行的寬度算；鍵盤在跳窗、side menu 時換成它們自己的說明）；滑鼠點到什麼；事的標題 `title_span`（每個畫面共用：做完刪除線（設定檔 `cross_out_done = false` 不畫，只剩灰色）；進行中粗體、前面加 🚧，emoji 固定 2 格寬、自帶顏色）；標題（和時間）前面當天的順序（`order_spans`：有 `order:N` 的事畫成一個方塊：只有數字本身（9 以內 1 格）、反白加粗（`REVERSED`：底色 = 那件事自己的顏色，優先度的紅橘黃、做完的灰），後面再空一格；`planner::time_and_title` 放在時間前面，所以事項欄、跳窗、週檢視都有，大月曆的格子和跨日的條（`month::item_line`、`bar_line`）也畫；任務頁照檔案順序、詳細框列得出欄位，都不畫）；標題前面日曆短名那一欄（`short_name`：事項所在日曆的 `Heading::short`，最多畫 8 格 `SHORT_WIDTH`；`short_column`：一個清單裡最寬的短名 = 欄寬，都沒有就是 0、不畫這一欄；`short_span`：那件的短名補空白到欄寬再空一格，`muted`，日曆沒短名的整格空白；事項欄的欄寬照同一個月列出的事算（`planner::item_line`，接在日期後面），週檢視照那一天的事算（`day::popup_line` 的 `column`，接在勾選框後面）；大月曆的格子、跳窗、任務頁不畫）、標題後面要接的 `after_title`（有 `owner` 欄位：` [Sam]`；有 body：` »`（`BODY_MARK`，East Asian Width N，「寫法規矩」那 11 個字型都有）；`muted`、不劃掉、不粗體）：版型 1 的事項欄、跳窗、週檢視、任務頁各自接在自己那一行的最後，大月曆的格子不接（太窄）；不放進 `title_span`（大月曆也用它、字會吃到刪除線和粗體）、`planner::time_and_title`、`day::popup_line`（跳窗假設最後一個 span 是標題，拿去換行、算拖曳選字）；跳窗換行時每一行都先扣掉它的寬度、接在標題最後一行後面（`title_cells` 在接之前算，拖曳複製不含它），跳窗的寬度也把它算進去；右下角的提示（`App::toast`）蓋在最下面一列的最右邊，前後各空一格，`notice` 色 | ✓ |
| `src/ui/tabs.rs` | 最上面的分頁列：四個版型 ` 1 calendar ` ` 2 month ` ` 3 tasks ` ` 4 week `（名字在 `texts.rs` 的 `tabs`），現在的版型是一整塊（`┃` 那格也算）：底色是 `selection` 往 theme 的背景混 25%（`Theme::tab_background`，比選取列淡一點），左邊一條淡一點的 `focus` 色 `┃`（`Theme::tab_bar`：往 `selection` 混 35%），字是粗體 `focus`；其他的 `muted`；每個分頁不管有沒有選到都佔一樣寬（`┃` 那格 + 字），換版型時字不動；點分頁 = 按那個數字鍵（`ui::tab_at`，`App::handle_normal_mouse` 最前面就判斷，跳窗、叫出來的 side menu 開著也能點）；設定檔 `tab_bar = false` 時 `ui::areas` 給它 0 列，那一列還給下面的畫面 | ✓ |
| `src/ui/tests.rs` | 畫面 test（大部分；說明頁、設定頁的在 `ui/help/tests.rs`、`ui/settings/tests.rs`）：預期畫面由 `tools/regen_ui_screens.py` 重算、寫回這個檔 | |
| `src/ui/months.rs` | 版型 1 的排版：每個月幾列、列號、捲到哪（只算數字） | |
| `src/ui/planner.rs` | 畫版型 1 的左右兩個框；月曆一天 `DAY_WIDTH` = 4 格（空格、靠右的日期 2 格、日期後面 1 格），寬度、標題列、滑鼠換算都從它算。日期後面那格是點點（`dots`：那天幾件事，數 `App::items_on`，跟著日曆勾選、隱藏做完的；點字 `⠂ ⠒ ⠖ ⠶`，最多 4 個；4 個點是同一個字、只能一個顏色，用那天還沒做完的事裡最急的那件的顏色（`dots_color`：最高的優先度，沒有就看有沒有假日的藍，都沒有就 `muted`；做完的、過去的行程不算）；設定檔 `[calendar] dots = false` 時那格空白、月曆寬度不變）；選到的那天沒點點是 `[17]`，有點點是 `[17⠒]`（`]` 放進下一天的第一個空格，一週最後一天的放進最後多的那格）；右邊事項欄選到的那件只墊底色，不加括號 | ✓ |
| `src/ui/side.rs` | 畫 side menu（標題下面兩個開關 + 一條線；選到哪一列記在 `App::side_row`（`SideRow`：`HideAll`、`HideDone`、`Calendar(第幾個)`），讀的時候用 `App::chosen_side_row`：沒有日曆時 `Calendar` 算「隱藏做完的」。「隱藏全部」全部日曆都沒勾時才是 ✓（`App::all_hidden`，不另外存），按了 = 全部取消勾選 / 全部勾回來；「隱藏做完的」切換 `[calendar_list] hide_done` 並馬上存進設定檔（任何畫面按 `.` 也一樣，`App::toggle_hide_done`：選到的那件照行號選回來，藏起來了就留在原位置，超過最後一件就選最後一件，跳窗空了就關掉，`App::keep_choice_in_range`）；上下移動照畫面的順序換算，`App::choose_group`；`[` `]` 跳到上一個 / 下一個最外層日曆，跳過裡面的（`App::jump_top_calendar`，跟任務頁的 `[` `]` 一樣：在裡面的日曆按 `[` 跳到它外層的前一個；前面沒有最外層日曆了，`[` 跳到最上面的「隱藏全部」；鍵盤在 side menu 時 `[` `]` 不換月份）；重新讀任務檔時開關照樣選著，選到的日曆照路徑找回來（在別處改檔、上面多了或少了日曆也一樣，`App::set_items`），它被刪了就選原本位置那個、超過最後一個就選最後一個）：日曆清單（日曆 = 任務檔的 `#` 分組，`App::groups`；底下還沒有事的標題也算；`#` 越少越上層，日曆 = 整條路徑 `Heading::parents` + 名字，清單照樹排、裡面的縮排 2 格；勾 / 取消一個日曆時裡面的日曆跟著一樣（`App::toggle_calendar`）；顯示與否只看自己的勾，不看外層（`App::is_shown` 看 `Group::includes`，任務頁的標題看 `Group::is`），所以外層沒勾、裡面有勾的照樣顯示）；封存的日曆（標題有 `archived:<日期>`，或在封存的日曆裡面，`Group::archived`）排在其他日曆後面（各自照樹排，`Group::list`）、一開始不勾；勾 / 取消外層時它不跟著變，「隱藏全部」關掉時也不勾回來；重新讀檔時封存的狀態變了就照一開始的（封存 = 不勾、拿掉 = 勾，`App::set_items`）；寬度是設定檔的 `[calendar_list] width`（22～60 格），沒寫 = 自動：跟著最長的名字，22～38 格（`CalendarListSettings::AUTO_MAX_WIDTH`）；設定頁在自動時按 `h` `l`，從畫面上的寬度開始調（`App::change_setting`）；滑鼠按住右框線（寬的時候旁邊那條主畫面的框線也算，`ui::on_side_border`）拖曳：移幾格寬幾格、變成固定寬度（`App::drag_side_border`，按下時的位置和寬度記在 `SideDrag`），放開才存進設定檔（`App::save_switch`）；雙擊右框線回到自動並馬上存（`App::press_side_border`，拖過之後再點不算雙擊）；有封存的日曆時清單分兩段（`side::areas`、`side::parts`）：上面進行中的最多 30 列（`RUNNING_MAX_ROWS`；沒有封存的就不限），一條「─── 已封存 ───」線（名字置中、`muted`），線下是封存的，縮排只算它外層也封存的（`App::side_level`：`CAIS > 2603_…` 封存了，在封存區從最左邊開始；`[` `]` 的最外層也照這個）；框太矮（放不下線和兩段各一列）就不分段，封存的接在後面。每段放不下時各自捲到選到的那個看得到（跑出框外才捲，點一下看得到的那個不會捲走；捲到哪記在 `App::side_top`、`App::side_archive_top`），右框線那段旁邊有捲軸；選在開關列時上面那段回到第一個 | ✓ |
| `src/ui/month.rs` | 版型 2（大月曆）：6 列等高的格子（`Grid`，畫畫面和滑鼠換算都用它）；一列是一整週（從一週的第一天開始，`[calendar] first_day_of_week`，預設星期日；跨月的那週兩個月的日子在同一列）；一週一週捲（`App::month_top`）；滾輪只捲畫面、選到的那天不動，可以捲到畫面外（`App::month_free` 記著捲的時候選到哪天，選的日子一變，畫面就照常跟著它） | ✓ |
| `src/ui/splash.rs` | 第一次開 rcal（和每次 `--sample`）時播的開場動畫（`Mode::Splash`，蓋住整個畫面，播 5.5 秒 = `SPLASH_FOR`）：靜的星空（固定位置的星星各自慢慢閃；其中三顆是點綴，在角落（寬和高外側的三分之一）：左上、右下各一顆金色（往橘飄），右上一顆藍色（往紫飄，`weekend` → `focus`））、大字 `roh-cal` 一個字一個字掉下來、越掉越快、落地後小彈一下（每欄 1～3 列高，`bounce_height`）才停、最下排揚起一點灰塵、停下來後顏色波浪、字都停下來（1.4 秒，`SETTLED`）才打出副標、日期慢慢浮現、3.6 秒（`GLINT_AT`）斜面閃光掃一次（每件事錯開），每 6 秒一顆流星（尾巴是 braille 點，`Dots`：一格 2 × 4 點，斜線才不會一階一階）；左下角灰字提示按任意鍵跳過；星星和流星不進中間那塊（`quiet`）。畫面全部由「播了幾秒」（`seconds`）算出來，同一個秒數畫出來一定一樣，test 直接帶秒數畫 | ✓ |
| `src/ui/week.rs` | 週檢視（`4`）：7 天，一列兩格、共四列（第 8 格是小月曆）；一天的事一件一行，太長切掉；7 天跟著選到的那天滑（見「週檢視」） | ✓ |
| `tools/` | 另外算預期畫面的 Python（見「改了畫面之後」） | |

## 一輪怎麼跑
```text
App::run 的迴圈
 ├─ App::update_today    今天 = 系統日期（開著過了半夜就換日；選到的那天不動）
 ├─ App::refresh_tasks   任務檔在別處改過（修改時間變了、內容跟畫面的不一樣）就重新載入，每個版型都跟著變
 ├─ 記下 terminal 大小（app.screen）
 ├─ ui::render
 │   ├─ 最上面一列：分頁列 tabs::render
 │   ├─ 主畫面：planner::render（版型 1）/ month::render（版型 2，見下面「版型 2」）/ tasks::render（任務頁）
 │   │   版型 1：
 │   │   ├─ Months::window_for    選取的那個月，右邊在月份裡捲到哪 → app.agenda_window
 │   │   ├─ Months::scrolled_to   整個畫面捲到哪                 → app.calendar_top
 │   │   ├─ Months::visible_rows  畫面上每一列是什麼
 │   │   └─ 一列一列畫，左右兩個框的同一列在同一個高度
 │   ├─ 跳窗（版型 2 那天的事、不夠寬時的 side menu、編輯框、詳細框、說明頁、設定頁）蓋在最上面；設定頁先捲到選到的那列（settings::scrolled）
 │   ├─ 確認框（confirm::render，問要不要打勾、刪、全部還原）再蓋在跳窗上面
 │   └─ 開場動畫（Mode::Splash）蓋住全部：splash::render，帶「播了幾秒」；播滿 5.5 秒（SPLASH_FOR），畫之前就關掉（App::end_finished_splash）
 └─ 等一個輸入，最多等 1 秒（REFRESH_EVERY；沒輸入就直接下一輪，回去檢查任務檔）；開場動畫播放中只等 33 毫秒（FRAME_EVERY），它才動得起來
     → App::handle_key / App::handle_mouse（滑鼠點的位置用 ui::click_at 換算）
     └─ 先看 App::mode（同時只會有一種）：開場動畫播放中，任何鍵、點一下、滾輪都只是跳過它（不清最下面一列的通知，
        剛打開時的「任務檔有 N 處寫錯」才看得到）；說明頁、設定頁（問要不要全部還原時，滑鼠給確認框）、確認框（問要不要打勾、刪）、編輯框、詳細框、改期中各自收按鍵和滑鼠，
        都沒開（Mode::Normal）才照鍵盤在哪個框處理；多一種模式時，沒處理到的 match compiler 會抓到
```
畫畫面和換算滑鼠位置用的是同一組 function（`ui::areas`、`inner_areas`、`visible_rows`），所以兩邊一定對得起來；改版面時改這幾個就好。

## 版型 1 的排版（`ui/months.rs`）
```text
 第 0 列 → │  10月 40 │  1  2  3  4 ││  10/3 讀完 The Book   ┃   一個月一塊：週數和事排成幾列，取多的那個，
           │       41 │  5  6 ...   ││  10/5 更新 VPN 憑證   ┃   但最多佔月曆的 2/3、最多 16 列（至少是週數）
           │       ...                                      │
           │──────────┼─────────────││──────── 還有 21 件 ─│   放不下的事在那一塊裡捲（window）：
           │  11月 44 │          1  ││  11/2 買生日禮物      │   右框線上有捲軸 ┃、下面那條線寫還有幾件
```

| 觀念 | 說明 |
| :- | :- |
| 列號 | 今天那個月的第一列是第 0 列，往下是正、往上是負；`block_start`、`block_at` 從第 0 列一個月一個月數過去 |
| 一塊 | 一個月 = `month_height` 列 + 1 條線；`month_height` = 排成幾列（`layout_height`）和上限取小的 |
| 分欄 | 只有 1 欄，再寬也一樣：一個月的第 i 列就是那個月的第 i 件（捲過的話加上捲了幾列，`Row::Week::item`） |
| 月份裡捲（`window`） | 只有選取的那個月會捲，其他月顯示前面幾件；記在 `App::agenda_window` |
| 整個畫面捲（`scrolled_to`） | 選取那週離上下邊緣至少留 2 列（像 vim 的 scrolloff），再讓要看的事也看得到 |
| 一行（`Entry`） | 右邊的一行 = 哪件事 + 列在哪天；`App::agenda()` 排好的順序就是右邊由上到下的順序（同一天：有 `order:N` 的最前面、數字小的在前（`order_key`，`Item::order`；同一個數字照後面的規則），再來是進行中 `[/]`、從上個月接過來的、沒時間的、照時間；一樣的照檔案順序。版型 2 的格子用 `App::items_on`：有 `order:N` 的最前面，再來是進行中、比較早開始的、照時間；跳窗用 `App::day_items`：排成樹、子任務接在上層後面，再照日曆分組），`agenda_index`、滑鼠點到的 `Click::Item` 都是這裡面的位置 |
| 要看的事 | 鍵盤在右邊 = 選到的那一行；鍵盤在月曆 = 選取那天的事 |

## 版型 2 的排版（`ui/month.rs`）
| 觀念 | 說明 |
| :- | :- |
| 格子 | 週數欄 5 格，7 天平分剩下的寬度（扣掉 7 條直線），除不盡的零頭從第一欄開始一欄多 1 格；6 列一樣高；除不盡留下來的列，接著畫後面的週（那一週的第一列放得下就畫，最後一週被下框切掉；`Grid::weeks`），只剩 1 列、放不下時那列算第 6 週的（捲動照樣看 6 週）。一列 = 一整週（從一週的第一天開始；週末的顏色看真的星期幾，星期日開始時在最左、最右兩欄），跨月的那週兩個月的日子在同一列。格線的每一段看它兩邊是哪兩天（`Rule`）：同一個月淡淡的，月底和下個月 1 號之間用框線的顏色，12/31 和 1/1 之間是粗線 `━` `┃`（`year_line` 色），所以月份的邊是一道階梯（像紙本月曆每個月的外框）；週數欄底下那段跟第一欄的一樣；交叉的地方粗細照四段各自的（`cross`）、顏色用四段裡最重的。設定檔 `[month] grid_lines = false`：不畫格線、格子緊貼著（`Grid::gap` = 0），多出來的格數給格子；只有月份交界照樣畫階梯線（`render_month_edges`，畫在格子之後）：直線畫在 1 號那格最左邊那格（格子裡每一行都是空白開頭，不會蓋到字），橫線畫在兩週之間空出來的一列（`Grid::week_gaps`：只有換月的兩週之間有，那幾列從格子高度扣） |
| 捲動 | `App::month_top` = 最上面那週的第一天（每次畫都對齊到那週的第一天，滾輪捲過的也是：在設定頁換了一週從哪天開始，畫面不會錯位）；`[` `]` = 1 號那週（`None`；一個月最多 6 週，整個月都看得到）；第一次換到版型 2（或離開後在版型 1 選了別天）、`t` = 選到的那週放第 2 列（`App::selected_week_on_row_2` 把最上面設成前一週，剛過去的那週還看得到；`rcal` 打開是版型 1，按 `2` 進來時選到的就是今天），選取的那週移出 6 列才一週一週捲；設定檔 `[month] center_cursor = true`：選取的那週固定在第 3 列（`month::scrolled`） |
| 選取那個月 | 選取的那天整格墊 `selection` 的底色（像 v1；日期不加括號）。選取的日期在哪個月：那個月的日期粗體（其他月份的日子不變灰，有月份的階梯線分開就夠了）。週數看那週裡選取那個月的日子（沒有就看那週第一天；只有跨年那週會不一樣）；有 1 號的那週，週數下面一行寫那個月（`Nov` / `11月`），1 月再下一行寫年份（`week_column_text`：跟週數一樣靠右；格子不夠高就少寫） |
| 選事 | `Tab` 進到選到那天的格子（見 `app/cells.rs`）：那格整格墊淡一點的底色（`Theme::cell_background`：`selection` 往背景混 40%；terminal 那套沒有背景色可混，就不墊），選到的那行墊 `selection`（`Lit`；選到的是跨日的條，條在那格的那段也墊）；選到的藏在 `+N` 後面時，最後一行換成它（`chosen_line`、`cell_lines`；條的行不能捲，其他天的條要對齊，所以不捲格子）。點一件事 = 選它（`month::item_at` 照畫的樣子換算，換上去的那行也算）；點 `+N` = 開那天的跳窗（`Click::More`） |
| 格子裡 | 第一行日期，下面一行一件事：先排一整列（`layout_row`）：跨多天的事每件在那一列佔同一行（`Bar::lane`，越早開始越上面，那一行空出來就給下一件用），一天的事再從上面填空著的行（順序 `App::items_on`：進行中最前面；進行中的不寫時間，格子太窄、🚧 之後就放不下標題，時間在跳窗看）；放不下就少列一件、最後一行 `+N`（空著的行不算）；跨多天的事最後畫（`render_bars`）：同一行連成一條 `range` 底色（第 2、4… 行用 `range_alt`，同色系亮一階，上下疊著的兩條才分得出來；`bar_line` 看 `Bar::lane` 單雙）、蓋過中間的格線、標題只寫在開頭，哪天那一行被 `+N` 佔了、或換了月份就斷開（新的那段再寫一次標題）；格子只有 1 行時畫點點；標題太長先往右借隔壁的格子（像試算表，`render_week`），只借**整格都空**的（那天沒有任何事）：隔壁只要有事，就算那一行空著也不借，不然借過去的字排在隔壁自己的事下面，看起來像隔壁那天的事；不借選取的那格，底色才乾淨；也不借到下個月的格子；還是放不下就切掉。選取的那天自己借出去的字，底色跟著字走（到字後面一格，跟字前面的空格對稱），看得出是那天的；借來的格子其他地方不上底色，不然像一次選了好幾天。選取的那天有底色分得出來，所以借得比較多：隔壁**那一行**空著就借（隔壁上面幾行有事也借）。設定檔 `[month] overflow = false`：都不借，每一行切在自己的格子。畫面 test 的任務檔是 `testdata/month.md` |

## 週檢視（`ui/week.rs`）
| 觀念 | 說明 |
| :- | :- |
| 格子 | 一列兩格、四列；高度四列平分，除不盡的從最上面一列開始多 1 列；寬度兩格平分，多 1 格給左邊（`week::boxes`，畫畫面和滑鼠換算都用它）。前 7 格是 7 天，先左右再往下；第 8 格（右下）是小月曆 |
| 小月曆 | 第 8 格，沒有標題。標題列和日期格借版型 1 的（`planner::header_cells`、`planner::day_cells`：點點、`[17]`、跨日底線都一樣），但欄位自己照固定寬度排（`week::render_columns`，框不到 40 格寬時右邊切掉；版型 1 用 `Layout`，窄的時候會把欄位擠小，兩邊不一樣）。從 7 天開始那週往下連著排，不分月份：最上面那週和有 1 號那週左邊寫月份；週數有 1/1 就看 1/1（那週是第 1 週）。畫面上的 7 天墊 `selection` 底色，它們在的週週數用亮的顏色。點日期 = 選那天（`week::click_at`），不在 7 天裡就從那天開始排（`App::click_calendar_day` 清掉 `week_top`） |
| 一格裡 | 上框寫日期（`Tue 11/17` / `11/17（二）`，`day_color` 的顏色），今天後面加「today / 今天」；選到的那天框線是 `focus` 色（鍵盤在 side menu 時不亮）。一件一行，跟跳窗同一種寫法（`day::popup_line`：勾選框或 `∙`、跨多天的日期、時間、標題），順序同大月曆格子（`App::items_on`）；不換行，右框前留 1 格空白、多的切掉。放不下時少列一件，最後一行靠右寫「還有 N 件，Enter 看全部」 |
| 選事 | `Tab` 之後鍵盤在選到那天的事上（見 `app/cells.rs`），選到的那件整列墊 `selection` 底色。那格放不下時跟著選到的那件捲（`App::cell_top` = 那天、第一件是第幾件；`week::scroll_top`：還在畫面上就不動、往上超出就讓它變第一件、往下超出就捲到剛好看得到）；捲下去了第一行寫「上面還有 N 件」，下面還放不下時最後一行寫「下面還有 N 件」（`week::window`；只捲 1 件時不寫「上面還有 1 件」，直接從頭排，那件就看得到）；那格不到 3 行時不寫這兩行，只排事。點一件事 = 選它、鍵盤進去（`Click::CellItem`，照最後一次畫的捲動換算），雙擊 = 打勾（先問）；點「還有 N 件」「上面 / 下面還有 N 件」= 開那天的跳窗（`Click::More`）；點格子其他地方 = 選那天、鍵盤回月曆 |
| 7 天怎麼滑 | `App::week_top` = 第一格那天；每次畫的時候（`week::first_day`）選到的那天跑到 7 天後面，就讓它變最後一格（`l` 在最後一格 = 滑一天），跑到前面就變第一格；在中間不動。`j` `k`、滾輪（`App::move_weeks`）連 `week_top` 一起移 7 天，選到的格子位置不變。`None` = 下次畫時從選到的那天開始：`t`、`[` `]`（`App::scroll_to_month`）、在別的版型選了別天再回來（`App::set_view`）。跳窗的 `h` `l`、改期這種只動選到的那天的，照「滑到邊」的規則跟上 |

## 改了畫面之後
1. 改 Rust，跑 `cargo test`：失敗的就是畫面變了的 test
2. 預期畫面**不要從 Rust 畫出來的結果抄**：照新的規格改 `tools/expected_screen.py`（它是另外寫的一份，兩邊一樣才算對），再跑 `python3 tools/regen_ui_screens.py`，用 `git diff src/ui/tests.rs` 看預期畫面變了哪裡、是不是你要的
3. 新增畫面 test：在 `tools/regen_ui_screens.py` 的 `PLAN` 加一筆（畫面最上面一列是分頁列，`expected_screen.py` 的高度把它算在內）；版型 2 的畫面加環境變數 `LAYOUT=2`、任務頁 `LAYOUT=3`、週檢視 `LAYOUT=4`（參數見 `expected_screen.py` 開頭）
4. 顏色不在 Python 裡：用 test 量關鍵格子的顏色（例：`colors_by_role`）
5. 一週預設從星期日開始；格子座標照星期一算、測的又不是週本身的 test 呼叫 `monday_first`（`ui/tests.rs`），有預期畫面的在 `PLAN` 那筆加 `MONDAY`

## 寫法規矩
- 程式的註解用英文（直白、精簡；2026-10-18 起，給國外的人也看得懂）；function 上面用 `///` 寫用途。這份文件和其他給自己看的筆記照樣用中文
- 畫面的字放 `texts.rs`、顏色放 `theme.rs`（畫面只講角色，例：`theme.today`），`ui/` 裡不寫死
- 錯誤處理用 `color_eyre::Result` + `?`，不用 `unwrap()`（test 例外）
- test 放哪：test 超過 100 行就搬到自己的檔 `<模組>/tests.rs`（例：`src/edit.rs` 的 test 在 `src/edit/tests.rs`，原本的檔只留 `#[cfg(test)] mod tests;`），程式和 test 分開讀；按鍵、打字、滑鼠這種每個 test 都要的小工具放 `src/test_utils.rs`，不要每個 test 檔自己抄一份；短的照樣寫在檔案最後的 `mod tests { ... }`。模組的路徑沒變（還是 `edit::tests`），`use super::*;` 照樣拿得到私有的東西；`include_str!` 的路徑從 test 檔自己的位置算
- commit 前 `cargo fmt`、`cargo clippy --all-targets -- -D warnings`、`cargo test` 都要乾淨；改到邏輯就補 test，寫完故意改壞一兩處，確認 test 抓得到
- 點點、符號只用 East Asian Width 是 N 或 Na 的字（都是 1 格；`•`、`●` 是 A，開了 CJK 寬字元的 terminal 會變 2 格）；查法：`python3 -c "import unicodedata as u; print(u.east_asian_width('•'))"`
- 新的符號也要查常見等寬字型有沒有：Windows 的 Cascadia Mono、Consolas，Linux 的 Ubuntu Sans Mono、DejaVu Sans Mono、Noto Sans Mono，Mac 的 SF Mono、Menlo，開發者常用的 JetBrains Mono、Fira Code、Source Code Pro、Hack；字型沒有的符號 terminal 會去別的字型借，可能畫錯（見「踩過的坑」）。查法：`fc-query --format='%{charset}' <字型檔>` 列出字型有的 code point 範圍
- commit 訊息：`<type>: <scope> | <summary>`，type 是 `feat` / `fix` / `refac` / `doc` / `style` / `test` / `chore` / `perf` / `ci`；改到按鍵、參數時同一個 commit 更新 README

## 踩過的坑
| 坑 | 怎麼避開 |
| :- | :- |
| `Line::styled(...)` 的顏色會套到**整列** | 同一列畫兩段字時，顏色放在 `Span` 上（例：表頭的日期、線上的「還有 N 件」） |
| TestBackend 裡，寬字元（中文）後半那格永遠是預設樣式 | 量顏色時跳過那格；`text_rows` 也是這樣把字接起來 |
| 跳窗蓋在月曆上時，左邊那格的中文字（佔 2 格）後半格會蓋到跳窗的左框線（ratatui 假設中文字後面那格是空的，不會送框線給 terminal） | 畫跳窗之前先呼叫 `ui::clear_wide_left_of` 把那格換成空白（編輯框、版型 2 的跳窗走 `ui::clear_with_ring`，它會清外面那一圈的左邊） |
| `cargo add ... \| head` | 管線一關，cargo 在寫 `Cargo.toml` 之前就被中斷；不要接 `head` |
| 含 `U+FE0F` 的 emoji（keycap `1️⃣` = 數字 + `U+FE0F` + `U+20E3`、`▶️`）會讓那一行往右歪一格：ratatui 0.30 的 `BufferDiff` 對這種 emoji 多送它後面那一格（原本不是空白時），而且不先移游標；tmux 3.7、Ghostty 把這種 emoji 算 2 格，多送的那格就落在下一格，後面整行跟著歪（跳窗蓋在大月曆上時就中） | 不用含 `U+FE0F` 的 emoji。當天順序的數字用反白的 ASCII 數字（`ui::order_spans`） |
| 字型沒有的符號，terminal 會去別的字型借，可能畫錯（Ghostty 1.4.0 跟韓文字型 PCMyungjo 借 `☐`，畫成暗底的小 `A`）；常借到中日韓的寬字型，Ghostty 看到後面接一般空格，就把借來的符號畫成 2 格，蓋掉空格 | 符號挑常見等寬字型都有的（見「寫法規矩」），勾選框是 `◌` / `✓`；勾選框一律用 `ui::check_box`：框後面接不斷行空格（U+00A0），看起來一樣，用到沒有這個符號的字型、要借字時，Ghostty 也不會撐大；test 的預期畫面寫成 `\u{a0}`（`tools/expected_screen.py` 的 `BOX_ON` / `BOX_OFF` 也一樣） |

## 跨多天的事（規則 3b，`@2026-10-20..2026-10-25`）
`Item::date` 是第一天、`Item::end` 是最後一天（只有一天是 `None`）；`Item::covers(day)` = 頭尾和中間每一天。

| 地方 | 怎麼顯示 |
| :- | :- |
| 月曆（版型 1） | 範圍內每一天的日期加底線（`planner::in_multi_day`；不改顏色，做完的任務不加）；同一件事蓋到的相鄰兩天，中間的格子（前一天的點點格、後一天日期前面的空格和括號）也畫底線，連成一條（`planner::ranges_on`，顏色用前一天日期的顏色，`underline_color`）；兩件緊貼的不連；換週（一週最後一天 → 下一列的第一天）、換月的地方斷開。兩件以上重疊的日期和中間的格子，底線改用 `range_overlap` 角色的顏色（`planner::range_underline`；ratatui 只有一種底線，畫不出雙底線；內建 theme 都用 `!!` 的橘色） |
| 大月曆（版型 2） | 範圍內的日子畫成一條（見上面「版型 2 的排版」的「格子裡」；換列、換月的地方斷開，下一段開頭再寫一次標題，時間只寫在真正開始那天），日期一樣加底線 |
| 右邊 | `App::agenda()` 在開始那天列一行，日期寫成範圍：`10/20~25`、跨月 `10/28~11/3`、跨年 `12/30~1/2`；碰到的之後每個月再各列一行（列在 1 號、排在那天最前面）。日期至少 5 格，比較長的把標題往右推 |
| 選取 | `Entry::is_on(day)`：那件事蓋到 `day`、而且這一行列在 `day` 那個月，就算那天的事（鍵盤在月曆時墊底色、右邊捲到它）；`Tab` 換到右邊時，比較早開始但蓋到選取那天的排在前面，先選它；在右邊上下選到它時，選取的日期本來就是它的日子就不動 |
| 字元 | `~` 是 East Asian Width Na（1 格）；`–`（en dash）是 A，不要用 |

## 可以改進的地方
- 大月曆選事時 `App::cell_items()`（`month::cell_items`）每次都重排那一週（`layout_row`），按一次鍵會排好幾次（`choose_next_cell`、`render`、點擊各一次）；任務檔幾百行時量不出差別。真的慢了，可以讓 `render` 把選到那週的排法記回 `app`
- `planner::render` 有 130 多行：捲動和兩個框都在裡面，可以拆成「算捲動」和「畫一列」。捲動的結果可以像設定頁一樣由 `ui::render` 記回 `app`（`planner::scrolled`、`month` 也一樣）：每個 render 就只要 `&App`，捲動也能不靠 TestBackend 單獨測
- `day_color`、`in_multi_day`、`date_text`、`open_item_color` 放在 `planner.rs`，但版型 2、任務頁、side menu 都在用：可以搬到 `ui.rs`
- `edit.rs` 認「這一行沒被改過」有兩份寫法（`find_line` 和 `replace_line` 裡自己比一次）；拿縮排有 `indent_of` 了，`add`、`replace` 還是自己寫一次：可以合成一個
- test 裡還有 17 處就地寫 `MouseEvent { ... }`（`ui/tests.rs` 8 處、`app/write/tests.rs` 5 處等）：可以改用 `test_utils::mouse` / `mouse_event`
- 任務頁捲動上下留 2 列：點一下靠近上下邊的那列，清單會捲動，第二下就點到別件，所以那幾列 double click 打不了勾（版型 2 的跳窗、side menu 已經改成跑出框外才捲）
- 操作說明比 80 格寬的：任務頁英文 105 格、中文 96 格（`o editor`、每組中間的 ` | ` 都加寬了），窄的 terminal 後面會被切掉；可以放不下時整段拿掉比較不重要的鍵（例：`q`、`,`），不要切在字中間
- `L`、`A` 縮排一律加 2 格空白：用 tab 縮排的檔（Obsidian 預設）會變成 tab、空白混著；可以改成照上面那件現有子任務的寫法
- `read_tasks` 和 `read_tasks_for_adding` 只差檔案不存在時怎麼辦：可以合成一個、多一個參數
- 顏色角色 `other_month` 現在只用在設定頁、說明頁用不到的那幾段（大月曆不再讓其他月份變灰），名字跟用途對不起來；要改名得想清楚使用者設定檔 `[colors]` 裡舊的名字怎麼辦
- 畫面 test 寫死很多座標：版面一動（例：拿掉一列）就要改一大片；可以改成先找到某個字在哪，再檢查它的顏色（設定頁的 test 已經改成「相對框的位置」，用 `y_of(Row)` 找列）
- `App::agenda()` 每次呼叫都重新排序：事很多（幾千件）時可能要先排好存起來
- `App::tasks_rows()` 每按一個鍵、每畫一次都重算，找子任務是兩層迴圈：事很多時可以先算好每件的子任務
- 任務頁選到的那件、展開的子任務是用行號記的：在別處改過、重新載入時也用 `edit::line_map` 跟著搬，但它假設只改了一段；別處一次改好幾段（或改到選到的那行、行數又變了）時對不到，會選回第一件
- 欄位（`key:value`）任何小寫 key 都算：標題裡剛好有 `re:invoice`、`mailto:x@y.z` 這種小寫的 `字:字` 會被當成欄位、從標題消失（規格有寫，要留在標題就寫成大寫 `Re:invoice`）
- body 裡 `- ` 開頭的行會被讀成子任務（規格寫了這個限制）：要在說明裡列清單得用 `1.`、`*` 之類的寫法
- rcal 裡不能編輯 body：詳細框只看得到，要改得開編輯器
- `refresh_tasks` 每秒看一次修改時間（`std::fs::metadata`）：很便宜，但不是馬上；要即時可以換成 `notify` crate 監看檔案（多一個 crate、多一條 thread）
- 開場動畫的小工具（`noise`、`gradient`、`cycle`、braille 的 `Dots`）都放在 `ui/splash.rs`（`mix` 分頁列也要用，已經搬到 `theme.rs`）：別的畫面要用（例：其他地方也要漸層色、braille 線）時，搬到 `ui.rs` 或自己一個 module
- `tools/expected_screen.py` 有 4 種畫面（版型 1、3、任務頁、side menu）擠在一個檔：可以一個版型一個檔，共用的（字寬、讀任務檔）放一起
