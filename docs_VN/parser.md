# `parser` — ngữ pháp thẻ và định danh thẻ

Tài liệu tham chiếu cho Phase 1 (`.md` → thẻ) và Phase 7 (import lại vẫn giữ lịch sử ôn tập).
File `.md` là nguồn đúng duy nhất, chỉ đọc. Fixture tham chiếu: `samples/ram-8086.md`
(sao từ `example_markdown/`), có đủ heading, hai cặp thẻ, math inline và display, một bảng
GFM nằm trong blockquote, và một `<svg>` inline lớn.

`docs_EN/parser.md` là bản gốc; file này dịch lại cùng nội dung. Khi hai bản khác nhau,
bản EN thắng.

## 1. Mô hình tài liệu

| Cấp | Trường | Nguồn |
|---|---|---|
| Deck | `decks(id, path, name)` | một file `.md` = một deck; `path` là đường dẫn file, `name` là tên file, hoặc heading `#` đầu tiên nếu bật `--title-from-heading` |
| Section | `cards.context` + `cards.section` | chuỗi heading `#`…`######` đang mở phía trên thẻ, kèm chỉ số của heading đó |
| Card | `cards(id, deck_id, hash, front, back, svg, context, problem, section, due, state, ...)` | một cặp blockquote `Question #n` / `Answer #n` |

Heading không bao giờ sinh ra thẻ. Heading tạo `context` cho các thẻ bên dưới và được hiện
phía trên mặt thẻ thành mỗi heading một dòng, mỗi cấp một cỡ chữ (`h1`…`h6`), để thẻ vẫn
đọc hiểu được khi tách khỏi file.

**Heading 1–3 cố định cho mỗi file** (môn → chương → dạng bài) và không mang thẻ.
**`#### Đề bài` / `#### Problem Statement`, và mọi heading sâu hơn, được lặp lại**
không giới hạn dưới cùng một `###`. Mỗi lần lặp là một đề riêng, có cách đánh số câu
`#1`…`#k` riêng. Trong fixture, hai khối `#### Đề bài` là heading thứ 4 và thứ 5, nên các
thẻ của chúng mang `context` kết thúc bằng `[…, Đề bài]` và `section` tương ứng là `4`, `5`.

## 2. Ngữ pháp khối thẻ

Một thẻ là hai blockquote cấp cao nhất liên tiếp, đúng thứ tự:

```
> **Question #<n>: <tiêu đề>**
>
> <nội dung mặt trước — đoạn văn, list, bảng, math, SVG>
                                            <- đúng một dòng trống
> **Answer #<n>: <tiêu đề>**
>
> <nội dung mặt sau>
```

Quy tắc, theo thứ tự xử lý:

1. **Ghép cặp.** Sau blockquote `Question #n`, blockquote cấp cao nhất kế tiếp phải bắt
   đầu bằng `Answer #n` cùng `n`. Dòng trống và nội dung không phải blockquote chen giữa
   được phép nhưng bị bỏ qua (không thuộc mặt nào). Nếu thiếu blockquote kế tiếp, sai `n`,
   hoặc đó lại là `Question`, câu hỏi được báo warning và bị bỏ — không bao giờ phát ra
   thẻ nửa vời.
2. **Dòng header.** Đoạn đầu của mỗi blockquote phải là
   `**Question #<n>: <tiêu đề>**` / `**Answer #<n>: <tiêu đề>**`, in đậm, `<n>` là số
   nguyên dương, tiêu đề tuỳ chọn (`**Question #3**` hợp lệ, tiêu đề rỗng). Khoảng trắng
   quanh `:`, dấu `#` thừa và dấu chấm cuối được chấp nhận.
3. **Thân.** Mọi thứ sau dòng header, bên trong blockquote, là một mặt của thẻ và được lưu
   dưới dạng **Markdown gốc đã bỏ marker blockquote** — không chuyển thành HTML.
   `front_md` và `back_md` là Markdown thuần để renderer duy nhất (`web/js/render.js`)
   xử lý giống nhau ở study mode và review mode. Các dòng `>` liên tiếp giữ nguyên dòng
   trống tương đối; một dòng `>` rỗng giữa hai đoạn thành một dòng trống.
4. **Số thứ tự.** `n` chỉ là nhãn, không phải định danh: nó được hiển thị và **đánh số lại
   từ `#1` trong từng khối heading**, nên `#1`/`#2` xuất hiện một lần cho mỗi `Đề bài`.
   Trùng `n` vì thế là bình thường và không báo warning; `section` phân biệt các khối và
   đổi số thứ tự không làm mất lịch sử (xem §4).
5. **Thứ tự thẻ.** Theo thứ tự xuất hiện của blockquote `Question` trong file, chỉ dùng để
   sắp xếp lần import đầu.
6. **Lồng nhau.** Blockquote lồng trong blockquote khác thuộc mặt đang chứa nó. Chỉ
   blockquote cấp cao nhất mới là ứng viên.
7. **Nội dung đề.** Thân của heading trong cùng nhất phía trên thẻ (`#### Đề bài`) trở thành
   `problem` của thẻ, dạng Markdown không có marker blockquote. Thẻ dưới heading không có
   thân nhận `problem` rỗng. Màn hình học hiện nội dung này thành **một thẻ riêng phía
   trên câu hỏi, cho mọi thẻ của section**, để câu hỏi không bao giờ bị đọc tách khỏi đề;
   `section` cho phép màn hình chỉ render lại đề khi section thay đổi.
8. **Hình trong đề.** Nội dung đề là cả một section, không phải chú thích, nên thường chứa
   hình hoặc bảng mà câu hỏi dựa vào. Các đoạn `<svg>` trong đó được tách vào
   **`problem_svg`** giống hệt hình của thẻ, để lại placeholder `<!--svg:N-->` trong
   `problem`. Hai danh sách độc lập: placeholder trong `problem` chỉ tra trong
   `problem_svg`, không bao giờ tra sang `svg` của thẻ.

## 3. Nội dung phải giữ nguyên khi parse

- **Math.** `$...$` và `$$...$$` giữ nguyên từng byte trong `front_md`/`back_md`; Rust không
  escape hay chuẩn hoá. Fixture có `$A_0$`, `$n$`, và display math với `\\,`, `\\times`,
  `\\Rightarrow`, `\\begin{cases}`.
  - `$` không được hiểu là tiền tệ: `$` theo sau bởi khoảng trắng, và `$` không đóng trong
    một đoạn, là văn bản thường (cùng quy tắc với Obsidian).
  - Khối `$$` có thể nằm trong blockquote và trải nhiều dòng; được ghi lại verbatim.
- **Bảng GFM.** Bảng pipe trong blockquote giữ cấu trúc cột. Dòng phân cách của fixture
  không đều (`|---|---|...|---|`, số cột không nhất thiết khớp header); parser không được
  từ chối bảng vì lý do này — pulldown-cmark chuẩn hoá bảng, và Markdown gốc dù sao cũng
  được lưu nguyên vẹn.
- **Inline SVG.** Mọi đoạn `<svg …>…</svg>` được tách vào `svg` (danh sách, theo thứ tự
  xuất hiện, giữ nguyên markup bên trong và các thuộc tính như `viewBox`, `width`,
  `height`, `currentColor`, `text-decoration="overline"`, và `<tspan>`). Việc tách chạy
  trên text gốc để bắt được cả SVG dạng event lẫn dạng block (luật HTML-block của
  CommonMark nếu không sẽ chia một `<svg>` dài trên một dòng thành các event khó đoán).
  - SVG bị bỏ khỏi thân Markdown khi render và được chèn lại đúng vị trí ban đầu, để study
    và review mode hiện hình đúng chỗ.
  - Mỗi `<svg>` phải well-formed, parse được bằng XML; SVG lỗi sinh warning cho thẻ và
    được giữ inline như văn bản thường thay vì bị mất.
  - `currentColor` nghĩa là hình theo `web/css/theme.css` (`#264653` ở light mode) — Rust
    không bao giờ đổi màu SVG.
- **Code fence.** Block fenced (```` ``` ```` hoặc `~~~`, kèm ngôn ngữ tuỳ chọn) dùng được ở
  **mọi phần** của thẻ: nội dung đề, câu hỏi và câu trả lời. Marker fence được giữ nguyên
  khi parse và `web/js/render.js` đổi thành `<pre><code class="language-xx">`. Các quy tắc
  renderer tuân theo:
  - Dãy đóng phải dài bằng hoặc hơn dãy mở, nên ví dụ ```` ```` ```` có thể chứa ```` ``` ````.
  - `$` trong fence hoặc inline span **không bao giờ** là math: snippet shell (`$HOME`,
    `$?`) và make (`$(CC)`) sẽ bị hỏng nếu không vậy.
  - Nội dung được escape HTML, không bao giờ được diễn giải; block thụt 4 dấu cách cũng
    là code.
  - Chữ trông giống header thẻ nằm trong fence không bao giờ thành thẻ.

## 4. Định danh thẻ và hash (Phase 7)

`hash` là thứ giữ lịch sử ôn tập qua các lần import lại. Định nghĩa:

```
hash = blake3(
    normalize(front_md)        // bỏ comment, xoá khoảng trắng cuối dòng,
    "\x00",                    // gộp 3+ dòng trống thành 2, trim hai đầu
    normalize(back_md),
)
```

- **Không tính vào hash:** nhãn `#n`, tiêu đề `Question`/`Answer`, đường heading, SVG,
  đường dẫn file, và mọi khác biệt chỉ là khoảng trắng.
- **Có tính:** Markdown đã chuẩn hoá của cả hai mặt. Sửa nội dung thật của thẻ tạo ra thẻ
  mới (mất lịch sử, đúng theo thiết kế), còn đổi số thứ tự, đổi vị trí dưới heading khác,
  hay di chuyển file thì giữ hash và giữ `srs_state`. Tiêu đề cũng không tính vào hash —
  nhưng dòng tiêu đề nằm *bên trong* blockquote, nên bước tách phải bỏ dòng header trước
  khi hash, nếu không sửa tiêu đề sẽ đổi `front_md`/`back_md` và reset lịch sử. Đánh đổi
  này là cố ý: sửa tiêu đề mất lịch sử, sửa heading hoặc số thứ tự thì không.
- **Phạm vi trùng:** trong một deck (`deck_id`). Hai thẻ giống nhau từng byte trong cùng
  file sẽ trùng; khi import, thẻ thứ hai bị bỏ kèm warning thay vì cướp lịch sử của thẻ đầu.
- **Diff khi import.** Với mỗi thẻ parse được: hash chưa có trong DB → insert (mới); hash
  đã có → cập nhật `front`/`back`/`svg`/`context` tại chỗ, giữ nguyên `srs_state` (giữ);
  dòng trong DB không còn được sinh ra → đánh dấu orphaned, giữ `srs_state` nhưng ẩn khỏi
  study; orphan chỉ bị xoá khi chạy rõ ràng `--prune` (Phase 7).

## 5. Cấu trúc dữ liệu

```rust
struct ParsedCard {
    number: u32,          // nhãn "#n", chỉ để hiển thị
    title_front: String,
    title_back: String,
    front_md: String,     // Markdown, đã bỏ marker blockquote
    back_md: String,
    svg: Vec<String>,     // các đoạn <svg>…</svg>, theo thứ tự tài liệu
    context: Vec<String>, // chuỗi heading
    line: usize,          // số dòng 1-based của header Question
}

struct ParseResult {
    deck_name: String,
    cards: Vec<ParsedCard>,
    warnings: Vec<Warning>, // question lẻ/không đóng, #n trùng, SVG hỏng, $…$ không đóng
}
```

`import --dry-run` in mỗi thẻ một dòng — `#n  context  front[:60]  (math: k, svg: m)` —
sau đó là danh sách warning, rồi tổng kết. Exit code 0 dù có warning; chỉ khác 0 khi không
đọc được input hoặc không tìm thấy thẻ nào.

## 6. Tiêu chí nghiệm thu Phase 1

Trên `samples/ram-8086.md`, parser phải sinh đúng **2** thẻ:

| # | context | mặt trước | mặt sau |
|---|---|---|---|
| 1 | Ghép nối RAM, ROM với vi xử lí / 8086 / Ghép nối RAM với 8086 cho biết địa chỉ bắt đầu, và giải mã dùng NAND gate / Đề bài | 1 đoạn, 2 `$…$` inline | 5 đoạn: văn xuôi có `$A_0$…$D_{15}$`, một khối `$$…$$` với `cases`, một bảng 4 hàng × 12 cột, đoạn kết có `C7FFEh` |
| 2 | (cùng chuỗi) | 1 đoạn (không có math) | đúng 1 `<svg>` được tách, `viewBox` 1060×500, phần thân còn lại rỗng |

Không có warning nào với fixture. Import lại file không đổi là no-op (cả hai thẻ `kept`);
sửa một từ trong Answer #1 sinh một thẻ mới và một orphan.
