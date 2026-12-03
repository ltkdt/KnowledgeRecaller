# Vi xử lý

## Chương ghép nối vi xử lý với bộ nhớ và ngoại vi

### Ghép nối RAM với 8086 cho biết địa chỉ bắt đầu, và giải mã dùng NAND gate

#### Đề bài

Ghép nối 2 IC 16K x 8 với vi xử lí 8086 để tạo thành RAM 32Kb với địa chỉ bắt đầu từ địa chỉ C0000h, giải mã địa chỉ bộ nhớ dùng cổng NAND.

> **Question #1: Cách chia địa chỉ**
> 
> Xác định vùng địa chỉ chẵn/lẻ mà mỗi IC phụ trách

> **Answer #1: Cách chia địa chỉ**
> 
> Xét vi xử lý 8086 có 20 bit địa chỉ từ $A_0$ đến $A_{19}$, 16 bit dữ liệu: 8 bit dữ liệu thấp từ $D_0$ đến $D_7$, 8 bit dữ liệu cao từ $D_8$ đến $D_{15}$.
> 
> Xét IC RAM: $$16\,\text{KB} = 2^{14} \times 8\,\text{bit} \Rightarrow \begin{cases} n = 14: A_1 \div A_{14} \\ m = 8: D_0 \div D_7,\ D_8 \div D_{15} \end{cases}$$
> 
> Địa chỉ bắt đầu `C0000h` = `1100 0000 0000 0000 0000`, nên các bit $A_{19} \div A_{15} = 11000$:
> 
> |A19|A18|A17|A16|A15|A14|A13|A12|A11|...|A1|A0|
> |---|---|---|---|---|---|---|---|---|---|---|---|
> |1|1|0|0|0|0|0|0|0|...|0|0|
> |1|1|0|0|0|1|1|1|1|...|1|0|
> |1|1|0|0|0|0|0|0|0|...|0|1|
> |1|1|0|0|0|1|1|1|1|...|1|1|
> 
> Khi đó vùng địa chỉ chẵn (low) là từ `C0000h` đến `C7FFEh`, vùng địa chỉ lẻ (high) là từ `C0001h` đến `C7FFFh`.

> **Question #2: Hình vẽ**
> 
> Vẽ sơ đồ ghép nối 2 IC RAM 16KB với 8086, thể hiện rõ các tín hiệu $\overline{RLE}$, $\overline{RHE}$, $\overline{WLE}$, $\overline{WHE}$

> **Answer #2: Hình vẽ**
> 
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1060 500" width="1060" height="500" font-family="sans-serif" font-size="15"> <g stroke="currentColor" fill="none" stroke-width="1.5"> <path d="M55 130 H90 M140 130 H190"/> <path d="M55 166 H90 M140 166 H190"/> <path d="M55 202 H90 M140 202 H190"/> <path d="M55 238 H190"/> <path d="M55 274 H190"/> <path d="M55 310 H190"/> <rect x="90" y="117" width="50" height="26"/> <rect x="90" y="153" width="50" height="26"/> <rect x="90" y="189" width="50" height="26"/> <rect x="190" y="105" width="70" height="230"/> <circle cx="265" cy="220" r="5"/> <path d="M270 220 H300"/> <path d="M300 220 V150 H344 a6 6 0 0 1 12 0 H374"/> <path d="M300 220 V390 H374"/> <rect x="380" y="30" width="150" height="160"/> <rect x="380" y="270" width="150" height="160"/> <path d="M420 225 V198 M490 225 V198"/> <path d="M420 465 V438 M490 465 V438"/> <rect x="850" y="40" width="80" height="56"/> <rect x="850" y="110" width="80" height="56"/> <rect x="850" y="180" width="80" height="56"/> <rect x="850" y="250" width="80" height="56"/> <path d="M690 54 H850"/> <path d="M690 82 H714 a6 6 0 0 1 12 0 H850"/> <path d="M690 152 H714 a6 6 0 0 1 12 0 H850"/> <path d="M690 222 H714 a6 6 0 0 1 12 0 H850"/> <path d="M720 54 V292 H850"/> <path d="M750 82 V124 H850"/> <path d="M780 152 V194 H850"/> <path d="M810 222 V264 H850"/> <path d="M930 68 H970 M930 138 H970 M930 208 H970 M930 278 H970"/> </g> <g stroke="currentColor" fill="none" stroke-width="3"> <path d="M95 60 H372"/> <path d="M350 60 V300 H372"/> <path d="M538 60 H602"/> <path d="M538 300 H602"/> </g> <g fill="currentColor" stroke="none"> <polygon points="372,145 380,150 372,155"/> <polygon points="372,385 380,390 372,395"/> <polygon points="370,54 380,60 370,66"/> <polygon points="370,294 380,300 370,306"/> <polygon points="540,54 530,60 540,66"/> <polygon points="600,54 610,60 600,66"/> <polygon points="540,294 530,300 540,306"/> <polygon points="600,294 610,300 600,306"/> <polygon points="415,198 420,190 425,198"/> <polygon points="485,198 490,190 495,198"/> <polygon points="415,438 420,430 425,438"/> <polygon points="485,438 490,430 495,438"/> <circle cx="300" cy="220" r="4"/> <circle cx="350" cy="60" r="4"/> <circle cx="720" cy="54" r="4"/> <circle cx="750" cy="82" r="4"/> <circle cx="780" cy="152" r="4"/> <circle cx="810" cy="222" r="4"/> </g> <g fill="currentColor" stroke="none"> <text x="15" y="135">A15</text> <text x="15" y="171">A16</text> <text x="15" y="207">A17</text> <text x="15" y="243">A18</text> <text x="15" y="279">A19</text> <text x="8" y="315">M/<tspan text-decoration="overline">IO</tspan></text> <text x="115" y="135" font-size="13" text-anchor="middle">NOT</text> <text x="115" y="171" font-size="13" text-anchor="middle">NOT</text> <text x="115" y="207" font-size="13" text-anchor="middle">NOT</text> <text x="225" y="225" text-anchor="middle" font-weight="bold">NAND</text> <text x="140" y="360" font-size="14" text-anchor="middle">Giải mã chọn chip</text> <text x="15" y="66">A1 ÷ A14</text> <text x="455" y="75" text-anchor="middle" font-weight="bold">RAM</text> <text x="455" y="97" text-anchor="middle" font-weight="bold">16KB</text> <text x="455" y="120" font-size="13" text-anchor="middle">(byte thấp)</text> <text x="388" y="155" font-size="14" text-decoration="overline">CE1</text> <text x="455" y="315" text-anchor="middle" font-weight="bold">RAM</text> <text x="455" y="337" text-anchor="middle" font-weight="bold">16KB</text> <text x="455" y="360" font-size="13" text-anchor="middle">(byte cao)</text> <text x="388" y="395" font-size="14" text-decoration="overline">CE2</text> <text x="570" y="48" text-anchor="middle">D0 ÷ D7</text> <text x="570" y="288" text-anchor="middle">D8 ÷ D15</text> <text x="420" y="245" text-anchor="middle" text-decoration="overline">RLE</text> <text x="490" y="245" text-anchor="middle" text-decoration="overline">WLE</text> <text x="420" y="485" text-anchor="middle" text-decoration="overline">RHE</text> <text x="490" y="485" text-anchor="middle" text-decoration="overline">WHE</text> <text x="682" y="59" text-anchor="end">A0</text> <text x="682" y="87" text-anchor="end" text-decoration="overline">RD</text> <text x="682" y="157" text-anchor="end" text-decoration="overline">BHE</text> <text x="682" y="227" text-anchor="end" text-decoration="overline">WR</text> <text x="890" y="73" text-anchor="middle" font-weight="bold">OR</text> <text x="890" y="143" text-anchor="middle" font-weight="bold">OR</text> <text x="890" y="213" text-anchor="middle" font-weight="bold">OR</text> <text x="890" y="283" text-anchor="middle" font-weight="bold">OR</text> <text x="976" y="73" text-decoration="overline">RLE</text> <text x="976" y="143" text-decoration="overline">RHE</text> <text x="976" y="213" text-decoration="overline">WHE</text> <text x="976" y="283" text-decoration="overline">WLE</text> <text x="840" y="340" font-size="14" text-anchor="middle">Tạo tín hiệu đọc/ghi từng byte</text> </g> </svg>

#### Đề bài

Ghép nối vi xử lý 8086 với IC ROM 8KB để tạo thành ROM 128KB tại địa chỉ bắt đầu `E0000h`, giải mã địa chỉ bộ nhớ sử dụng IC giải mã và địa chỉ các IC liên tục và liền nhau.

> **Question #1: Dải địa chỉ của từng IC**
>
> Xác định số bit địa chỉ của từng phần và dải địa chỉ chẵn (low), lẻ (high) mà từng IC ROM phụ trách.

> **Answer #1: Dải địa chỉ của từng IC**
>
> Xét IC ROM:
> $$8\,\text{KB} = 2^{13} \times 8\,\text{bit} \Rightarrow \begin{cases} n = 13: A_1 \div A_{13} \\ m = 8: D_0 \div D_7,\ D_8 \div D_{15} \end{cases}$$
>
> ROM 128KB gồm 64KB ở byte thấp (địa chỉ chẵn) và 64KB ở byte cao (địa chỉ lẻ), nên cần 8 IC cho mỗi bên, tổng cộng 16 IC, tương ứng 3 bit giải mã. Phân chia các bit địa chỉ của 8086:
>
> - $A_1 \div A_{13}$: phần địa chỉ thay đổi (13 bit)
> - $A_{14}, A_{15}, A_{16}$: phần địa chỉ giải mã (3 bit)
> - $A_{17} \div A_{19}$: phần địa chỉ cố định, bằng $111$ (3 bit)
> - $A_0$: phân biệt địa chỉ chẵn (byte thấp) và lẻ (byte cao)
>
> Hai hàng đại diện cho địa chỉ đầu và cuối của $IC_1$ (byte thấp), các IC còn lại chỉ khác nhau ở $A_{16}A_{15}A_{14}$:
>
> | A19 | A18 | A17 | A16 | A15 | A14 | A13 | A12 | A11 | ... | A1 | A0 |
> |-----|-----|-----|-----|-----|-----|-----|-----|-----|-----|----|----|
> | 1 | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ... | 0 | 0 |
> | 1 | 1 | 1 | 0 | 0 | 0 | 1 | 1 | 1 | ... | 1 | 0 |
>
> Khi đó ta có:
>
> | IC | A16 A15 A14 | Địa chỉ chẵn (low) | Địa chỉ lẻ (high) |
> |----|-------------|--------------------|-------------------|
> | $IC_1$ | 000 | `E0000h` → `E3FFEh` | `E0001h` → `E3FFFh` |
> | $IC_2$ | 001 | `E4000h` → `E7FFEh` | `E4001h` → `E7FFFh` |
> | $IC_3$ | 010 | `E8000h` → `EBFFEh` | `E8001h` → `EBFFFh` |
> | $IC_4$ | 011 | `EC000h` → `EFFFEh` | `EC001h` → `EFFFFh` |
> | $IC_5$ | 100 | `F0000h` → `F3FFEh` | `F0001h` → `F3FFFh` |
> | $IC_6$ | 101 | `F4000h` → `F7FFEh` | `F4001h` → `F7FFFh` |
> | $IC_7$ | 110 | `F8000h` → `FBFFEh` | `F8001h` → `FBFFFh` |
> | $IC_8$ | 111 | `FC000h` → `FFFFEh` | `FC001h` → `FFFFFh` |

> **Question #2: Hình vẽ bộ giải mã**
>
> Vẽ bộ giải mã 3-8 dùng để tạo các tín hiệu chọn chip $\overline{CE_1} \div \overline{CE_8}$, thể hiện rõ đầu vào là các bit địa chỉ và các chân điều khiển $G_1$, $\overline{G2A}$, $\overline{G2B}$.

> **Answer #2: Hình vẽ bộ giải mã**
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 600 440" width="600" height="440" font-family="sans-serif" font-size="15">
>   <g stroke="currentColor" fill="none" stroke-width="1.5">
>     <rect x="300" y="35" width="120" height="315"/>
>     <path d="M55 75 H292 M55 111 H292 M55 147 H292"/>
>     <path d="M55 219 H292"/>
>     <path d="M235 367 V255"/>
>     <path d="M235 255 H292 M235 291 H292"/>
>     <rect x="110" y="317" width="70" height="100"/>
>     <circle cx="185" cy="367" r="5"/>
>     <path d="M190 367 H235"/>
>     <path d="M55 330 H110 M55 355 H110 M55 380 H110 M55 405 H110"/>
>     <path d="M420 75 H492 M420 111 H492 M420 147 H492 M420 183 H492 M420 219 H492 M420 255 H492 M420 291 H492 M420 327 H492"/>
>   </g>
>   <g fill="currentColor" stroke="none">
>     <polygon points="292,70 300,75 292,80"/>
>     <polygon points="292,106 300,111 292,116"/>
>     <polygon points="292,142 300,147 292,152"/>
>     <polygon points="292,214 300,219 292,224"/>
>     <polygon points="292,250 300,255 292,260"/>
>     <polygon points="292,286 300,291 292,296"/>
>     <polygon points="492,70 500,75 492,80"/>
>     <polygon points="492,106 500,111 492,116"/>
>     <polygon points="492,142 500,147 492,152"/>
>     <polygon points="492,178 500,183 492,188"/>
>     <polygon points="492,214 500,219 492,224"/>
>     <polygon points="492,250 500,255 492,260"/>
>     <polygon points="492,286 500,291 492,296"/>
>     <polygon points="492,322 500,327 492,332"/>
>     <circle cx="235" cy="255" r="4"/>
>     <circle cx="235" cy="291" r="4"/>
>   </g>
>   <g fill="currentColor" stroke="none">
>     <text x="360" y="54" text-anchor="middle" font-weight="bold">74LS138</text>
>     <text x="360" y="372" font-size="13" text-anchor="middle">Bộ giải mã 3-8</text>
>     <text x="15" y="80">A14</text>
>     <text x="15" y="116">A15</text>
>     <text x="15" y="152">A16</text>
>     <text x="15" y="224">+5V</text>
>     <text x="308" y="80">A</text>
>     <text x="308" y="116">B</text>
>     <text x="308" y="152">C</text>
>     <text x="308" y="224">G1</text>
>     <text x="308" y="260" text-decoration="overline">G2A</text>
>     <text x="308" y="296" text-decoration="overline">G2B</text>
>     <text x="412" y="80" text-anchor="end">Y0</text>
>     <text x="412" y="116" text-anchor="end">Y1</text>
>     <text x="412" y="152" text-anchor="end">Y2</text>
>     <text x="412" y="188" text-anchor="end">Y3</text>
>     <text x="412" y="224" text-anchor="end">Y4</text>
>     <text x="412" y="260" text-anchor="end">Y5</text>
>     <text x="412" y="296" text-anchor="end">Y6</text>
>     <text x="412" y="332" text-anchor="end">Y7</text>
>     <text x="508" y="80" text-decoration="overline">CE1</text>
>     <text x="508" y="116" text-decoration="overline">CE2</text>
>     <text x="508" y="152" text-decoration="overline">CE3</text>
>     <text x="508" y="188" text-decoration="overline">CE4</text>
>     <text x="508" y="224" text-decoration="overline">CE5</text>
>     <text x="508" y="260" text-decoration="overline">CE6</text>
>     <text x="508" y="296" text-decoration="overline">CE7</text>
>     <text x="508" y="332" text-decoration="overline">CE8</text>
>     <text x="15" y="335">A17</text>
>     <text x="15" y="360">A18</text>
>     <text x="15" y="385">A19</text>
>     <text x="15" y="410">M/<tspan text-decoration="overline">IO</tspan></text>
>     <text x="145" y="372" text-anchor="middle" font-weight="bold">NAND</text>
>   </g>
> </svg>
>
> Bộ giải mã chỉ hoạt động khi $G_1 = 1$ và $\overline{G2A} = \overline{G2B} = 0$, tức là $A_{19}A_{18}A_{17} = 111$ và $M/\overline{IO} = 1$ (đầu ra cổng NAND bằng 0). Khi đó $A_{16}A_{15}A_{14}$ chọn một trong 8 đầu ra, kéo $\overline{CE_1} \div \overline{CE_8}$ tương ứng xuống mức thấp. Mỗi $\overline{CE_i}$ được nối chung cho cả $IC_i$ byte thấp và $IC_i$ byte cao.