# Điện tử tương tự I

## Chương 3: Mạch diode – Chỉnh lưu, lọc tụ và ổn áp (mục 3.5)

*Nguồn bài tập: Fundamentals of Microelectronics – Behzad Razavi, Chapter 3 (mục 3.5.1–3.5.2, tr. 119–121 / PDF 120–122). Quy ước mặc định: $V_{D,on} = 800\text{ mV}$, $V_T = 26\text{ mV}$.*

### Chỉnh lưu bán kỳ và toàn kỳ có tụ lọc

#### Đề bài

**Bài 3.36 (Razavi, tr. 119 / PDF 120):** Giả sử mạch chỉnh lưu bán kỳ như hình vẽ (Fig. 3.32) cấp cho tải $R_L = 100\ \Omega$ với biên độ đỉnh ngõ vào $V_p = 3.5\text{ V}$. Với tụ lọc $C_1 = 1000\ \mu\text{F}$ và tần số nguồn $f_{in} = 60\text{ Hz}$, tính biên độ gợn sóng (ripple peak-to-peak) $V_R$.

<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 420 185" width="420" height="185">
  <g stroke="currentColor" fill="none" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" font-family="sans-serif" font-size="13">
    <text x="210" y="20" text-anchor="middle" fill="currentColor" stroke="none" font-weight="bold">Mạch chỉnh lưu bán kỳ có tụ lọc (Fig. 3.32a)</text>
    <!-- Nguồn AC Vin -->
    <circle cx="65" cy="100" r="20"/>
    <path d="M55,100 Q60,90 65,100 T75,100"/>
    <text x="36" y="104" text-anchor="end" fill="currentColor" stroke="none">Vin</text>
    <text x="65" y="75" text-anchor="middle" fill="currentColor" stroke="none" font-size="11">+</text>
    <text x="65" y="132" text-anchor="middle" fill="currentColor" stroke="none" font-size="11">−</text>
    <line x1="65" y1="80" x2="65" y2="55"/>
    <line x1="65" y1="55" x2="145" y2="55"/>
    <!-- Diode D1 -->
    <polygon points="145,44 145,66 168,55" fill="none"/>
    <line x1="168" y1="44" x2="168" y2="66"/>
    <text x="156" y="38" text-anchor="middle" fill="currentColor" stroke="none">D1</text>
    <line x1="168" y1="55" x2="345" y2="55"/>
    <!-- Đường dưới -->
    <line x1="65" y1="120" x2="65" y2="150"/>
    <line x1="65" y1="150" x2="345" y2="150"/>
    <!-- Nút C1 -->
    <circle cx="235" cy="55" r="2.5" fill="currentColor"/>
    <circle cx="235" cy="150" r="2.5" fill="currentColor"/>
    <line x1="235" y1="55" x2="235" y2="96"/>
    <line x1="221" y1="96" x2="249" y2="96"/>
    <line x1="221" y1="106" x2="249" y2="106"/>
    <line x1="235" y1="106" x2="235" y2="150"/>
    <text x="214" y="105" text-anchor="end" fill="currentColor" stroke="none">C1</text>
    <!-- Tải RL -->
    <circle cx="305" cy="55" r="2.5" fill="currentColor"/>
    <circle cx="305" cy="150" r="2.5" fill="currentColor"/>
    <line x1="305" y1="55" x2="305" y2="75"/>
    <path d="M305,75 L312,80 L298,89 L312,98 L298,107 L312,116 L298,125 L305,130"/>
    <line x1="305" y1="130" x2="305" y2="150"/>
    <text x="292" y="105" text-anchor="end" fill="currentColor" stroke="none">RL</text>
    <!-- Ngõ ra Vout -->
    <circle cx="348" cy="55" r="3.2"/>
    <circle cx="348" cy="150" r="3.2"/>
    <text x="360" y="60" fill="currentColor" stroke="none">+</text>
    <text x="360" y="105" fill="currentColor" stroke="none">Vout</text>
    <text x="360" y="154" fill="currentColor" stroke="none">−</text>
  </g>
</svg>

> **Question #1: Biên độ gợn sóng chỉnh lưu bán kỳ**
>
> Viết công thức xấp xỉ $V_R$ cho mạch chỉnh lưu bán kỳ có tụ lọc và tính giá trị số.

> **Answer #1: Biên độ gợn sóng chỉnh lưu bán kỳ**
>
> Khi $R_L C_1 \gg T_{in} = 1/f_{in}$, tụ $C_1$ phóng điện gần tuyến tính qua $R_L$ trong gần trọn một chu kỳ $T_{in}$ từ đỉnh $V_p - V_{D,on}$:
>
> $$V_R \approx \frac{V_p - V_{D,on}}{R_L C_1 f_{in}}$$
>
> Thay số ($V_p = 3.5\text{ V}$, $V_{D,on} = 0.8\text{ V}$, $R_L = 100\ \Omega$, $C_1 = 1000\ \mu\text{F} = 10^{-3}\text{ F}$, $f_{in} = 60\text{ Hz}$):
>
> $$V_R \approx \frac{3.5 - 0.8}{100 \times 10^{-3} \times 60} = \frac{2.7}{6} = 0.45\text{ V} = 450\text{ mV}$$
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 420 155" width="420" height="155">
>   <g stroke="currentColor" fill="none" stroke-width="1.5" font-family="sans-serif" font-size="11">
>     <text x="210" y="17" text-anchor="middle" fill="currentColor" stroke="none" font-size="12" font-weight="bold">Dạng sóng ngõ ra và độ gợn VR (bán kỳ)</text>
>     <!-- Trục -->
>     <line x1="40" y1="125" x2="395" y2="125"/>
>     <line x1="40" y1="140" x2="40" y2="28"/>
>     <text x="398" y="129" fill="currentColor" stroke="none">t</text>
>     <!-- Vin nét đứt -->
>     <path d="M40,125 Q80,22 120,125 Q160,152 200,125 Q240,22 280,125 Q320,152 360,125" stroke-dasharray="4,4" stroke-opacity="0.5"/>
>     <!-- Vout -->
>     <path d="M55,125 Q72,42 88,42 L222,68 Q232,42 248,42 L378,68" stroke-width="2.2"/>
>     <!-- Đường mức -->
>     <line x1="36" y1="42" x2="380" y2="42" stroke-dasharray="3,3" stroke-opacity="0.5"/>
>     <line x1="222" y1="68" x2="380" y2="68" stroke-dasharray="3,3" stroke-opacity="0.5"/>
>     <text x="34" y="45" text-anchor="end" fill="currentColor" stroke="none">2.7V</text>
>     <!-- Mũi tên VR -->
>     <line x1="368" y1="42" x2="368" y2="68"/>
>     <polygon points="368,42 365,48 371,48" fill="currentColor"/>
>     <polygon points="368,68 365,62 371,62" fill="currentColor"/>
>     <text x="376" y="59" fill="currentColor" stroke="none" font-weight="bold">VR</text>
>     <!-- Chu kỳ T -->
>     <line x1="88" y1="108" x2="248" y2="108" stroke-dasharray="2,2"/>
>     <text x="168" y="103" text-anchor="middle" fill="currentColor" stroke="none">Tin = 1/60 s</text>
>   </g>
> </svg>

#### Đề bài

**Bài 3.37 (Razavi, tr. 119 / PDF 120):** Một bộ nguồn (adaptor) $3\text{ V}$ dùng mạch chỉnh lưu bán kỳ phải cấp dòng điện $I_L = 0.5\text{ A}$ với độ gợn tối đa $V_R = 300\text{ mV}$. Với tần số $f_{in} = 60\text{ Hz}$, tính giá trị tối thiểu của tụ lọc $C_1$.

> **Question #1: Chọn tụ lọc theo dòng tải và độ gợn cho phép**
>
> Tính $C_{1,\min}$ cho mạch chỉnh lưu bán kỳ.

> **Answer #1: Chọn tụ lọc theo dòng tải và độ gợn cho phép**
>
> Với tải được xấp xỉ bởi dòng không đổi $I_L$, độ sụt áp trên tụ trong một chu kỳ $T_{in} = 1/f_{in}$ là:
>
> $$V_R \approx \frac{I_L}{C_1 f_{in}} \Rightarrow C_{1,\min} = \frac{I_L}{V_R f_{in}}$$
>
> Thay $I_L = 0.5\text{ A}$, $V_R = 0.3\text{ V}$, $f_{in} = 60\text{ Hz}$:
>
> $$C_{1,\min} = \frac{0.5}{0.3 \times 60} \approx 27.78\text{ mF} = 27\,778\ \mu\text{F}$$
>
> *Nhận xét:* Giá trị tụ rất lớn vì chỉnh lưu bán kỳ có chu kỳ phóng điện dài gấp đôi chỉnh lưu toàn kỳ.

#### Đề bài

**Bài 3.41 (Razavi, tr. 119 / PDF 120):** Mạch chỉnh lưu cầu toàn kỳ (Fig. 3.38) được cấp nguồn sin $V_{in} = V_0 \cos \omega t$ với $V_0 = 3\text{ V}$ và $\omega = 2\pi(60\text{ Hz})$. Giả sử $V_{D,on} = 800\text{ mV}$, tính biên độ gợn sóng $V_R$ khi dùng tụ lọc $C_1 = 1000\ \mu\text{F}$ và tải $R_L = 30\ \Omega$.

<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 460 190" width="460" height="190">
  <g stroke="currentColor" fill="none" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" font-family="sans-serif" font-size="12">
    <text x="230" y="19" text-anchor="middle" fill="currentColor" stroke="none" font-size="13" font-weight="bold">Mạch chỉnh lưu cầu toàn kỳ có tụ lọc (Fig. 3.38)</text>
    <!-- Nguồn Vin -->
    <circle cx="58" cy="100" r="19"/>
    <path d="M48,100 Q53,90 58,100 T68,100"/>
    <text x="31" y="104" text-anchor="end" fill="currentColor" stroke="none">Vin</text>
    <line x1="58" y1="81" x2="58" y2="55"/>
    <line x1="58" y1="55" x2="175" y2="55"/>
    <line x1="58" y1="119" x2="58" y2="145"/>
    <line x1="58" y1="145" x2="175" y2="145"/>
    <!-- Cầu diode -->
    <polygon points="175,55 130,100 175,145 220,100" stroke-width="1.4"/>
    <!-- 4 ký hiệu diode đơn giản trên 4 cạnh -->
    <circle cx="175" cy="55" r="2.5" fill="currentColor"/>
    <circle cx="175" cy="145" r="2.5" fill="currentColor"/>
    <circle cx="130" cy="100" r="2.5" fill="currentColor"/>
    <circle cx="220" cy="100" r="2.5" fill="currentColor"/>
    <!-- D2 (trên-trái: mũi tên hướng lên-phải) -->
    <polygon points="145,73 157,85 162,68" fill="currentColor"/>
    <text x="135" y="70" fill="currentColor" stroke="none">D2</text>
    <!-- D3 (trên-phải: mũi tên hướng xuống-phải) -->
    <polygon points="193,65 186,80 205,82" fill="none"/>
    <line x1="200" y1="68" x2="188" y2="80"/>
    <text x="206" y="70" fill="currentColor" stroke="none">D3</text>
    <!-- D4 (dưới-trái: mũi tên hướng xuống-phải) -->
    <polygon points="150,115 162,127 145,132" fill="none"/>
    <line x1="158" y1="118" x2="146" y2="130"/>
    <text x="133" y="138" fill="currentColor" stroke="none">D4</text>
    <!-- D1 (dưới-phải: mũi tên hướng lên-phải) -->
    <polygon points="192,122 204,110 206,129" fill="currentColor"/>
    <text x="206" y="138" fill="currentColor" stroke="none">D1</text>
    <!-- Đầu ra cầu (giữa trái/phải của hình thoi) -->
    <line x1="220" y1="100" x2="265" y2="100"/>
    <line x1="265" y1="100" x2="265" y2="62"/>
    <line x1="265" y1="62" x2="405" y2="62"/>
    <line x1="130" y1="100" x2="112" y2="100"/>
    <line x1="112" y1="100" x2="112" y2="170"/>
    <line x1="112" y1="170" x2="405" y2="170"/>
    <!-- Tụ C1 -->
    <circle cx="305" cy="62" r="2.5" fill="currentColor"/>
    <circle cx="305" cy="170" r="2.5" fill="currentColor"/>
    <line x1="305" y1="62" x2="305" y2="110"/>
    <line x1="291" y1="110" x2="319" y2="110"/>
    <line x1="291" y1="120" x2="319" y2="120"/>
    <line x1="305" y1="120" x2="305" y2="170"/>
    <text x="285" y="119" text-anchor="end" fill="currentColor" stroke="none">C1</text>
    <!-- Tải RL -->
    <circle cx="365" cy="62" r="2.5" fill="currentColor"/>
    <circle cx="365" cy="170" r="2.5" fill="currentColor"/>
    <line x1="365" y1="62" x2="365" y2="90"/>
    <path d="M365,90 L372,95 L358,104 L372,113 L358,122 L372,131 L358,140 L365,145"/>
    <line x1="365" y1="145" x2="365" y2="170"/>
    <text x="352" y="119" text-anchor="end" fill="currentColor" stroke="none">RL</text>
    <circle cx="408" cy="62" r="3"/>
    <circle cx="408" cy="170" r="3"/>
    <text x="418" y="119" fill="currentColor" stroke="none">Vout</text>
  </g>
</svg>

> **Question #1: Biên độ gợn sóng chỉnh lưu cầu toàn kỳ**
>
> Viết công thức tính $V_R$ cho chỉnh lưu cầu toàn kỳ (chú ý sụt áp $2V_{D,on}$ và tần số nạp $2f_{in}$) rồi tính giá trị số.

> **Answer #1: Biên độ gợn sóng chỉnh lưu cầu toàn kỳ**
>
> Mỗi nửa chu kỳ có **2 diode** dẫn nối tiếp, nên đỉnh ngõ ra là $V_p - 2V_{D,on}$, và tần số nạp tụ gấp đôi ($2f_{in}$):
>
> $$V_R \approx \frac{V_p - 2V_{D,on}}{2 R_L C_1 f_{in}}$$
>
> Thay $V_p = 3\text{ V}$, $V_{D,on} = 0.8\text{ V}$, $R_L = 30\ \Omega$, $C_1 = 1000\ \mu\text{F} = 10^{-3}\text{ F}$, $f_{in} = 60\text{ Hz}$:
>
> $$V_R \approx \frac{3 - 2(0.8)}{2 \times 30 \times 10^{-3} \times 60} = \frac{1.4}{3.6} \approx 0.389\text{ V} = 388.9\text{ mV}$$

### Ổn áp dùng chuỗi diode (Voltage Regulation)

#### Đề bài

**Bài 3.43 (Razavi, tr. 120 / PDF 121):** Trong mạch ổn áp dùng chuỗi 3 diode như hình vẽ (Fig. 3.43), ba diode đang dẫn dòng $I_D = 5\text{ mA}$ và tải tiêu thụ dòng $I_L = 20\text{ mA}$. Nếu dòng tải tăng từ $20\text{ mA}$ lên $21\text{ mA}$, tính độ thay đổi điện áp trên chuỗi 3 diode. Giả sử $R_1 \gg 3r_d$ và $V_T = 26\text{ mV}$.

<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 430 185" width="430" height="185">
  <g stroke="currentColor" fill="none" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" font-family="sans-serif" font-size="12">
    <text x="215" y="18" text-anchor="middle" fill="currentColor" stroke="none" font-size="13" font-weight="bold">Mạch ổn áp bằng 3 diode nối tiếp (Fig. 3.43)</text>
    <!-- Khối chỉnh lưu cầu -->
    <rect x="35" y="65" width="90" height="55" rx="4"/>
    <text x="80" y="88" text-anchor="middle" fill="currentColor" stroke="none" font-size="11">Diode</text>
    <text x="80" y="104" text-anchor="middle" fill="currentColor" stroke="none" font-size="11">Bridge</text>
    <!-- Đường nguồn sau chỉnh lưu -->
    <line x1="125" y1="75" x2="210" y2="75"/>
    <line x1="125" y1="110" x2="125" y2="160"/>
    <line x1="125" y1="160" x2="365" y2="160"/>
    <!-- Tụ C1 -->
    <circle cx="170" cy="75" r="2.5" fill="currentColor"/>
    <circle cx="170" cy="160" r="2.5" fill="currentColor"/>
    <line x1="170" y1="75" x2="170" y2="112"/>
    <line x1="158" y1="112" x2="182" y2="112"/>
    <line x1="158" y1="121" x2="182" y2="121"/>
    <line x1="170" y1="121" x2="170" y2="160"/>
    <text x="152" y="120" text-anchor="end" fill="currentColor" stroke="none">C1</text>
    <!-- R1 -->
    <path d="M210,75 L215,68 L223,82 L231,68 L239,82 L247,68 L252,75"/>
    <text x="231" y="60" text-anchor="middle" fill="currentColor" stroke="none">R1</text>
    <line x1="252" y1="75" x2="365" y2="75"/>
    <!-- 3 diode nối tiếp -->
    <circle cx="290" cy="75" r="2.5" fill="currentColor"/>
    <circle cx="290" cy="160" r="2.5" fill="currentColor"/>
    <line x1="290" y1="75" x2="290" y2="85"/>
    <polygon points="282,85 298,85 290,99"/>
    <line x1="282" y1="99" x2="298" y2="99"/>
    <line x1="290" y1="99" x2="290" y2="110"/>
    <polygon points="282,110 298,110 290,124"/>
    <line x1="282" y1="124" x2="298" y2="124"/>
    <line x1="290" y1="124" x2="290" y2="135"/>
    <polygon points="282,135 298,135 290,149"/>
    <line x1="282" y1="149" x2="298" y2="149"/>
    <line x1="290" y1="149" x2="290" y2="160"/>
    <text x="275" y="122" text-anchor="end" fill="currentColor" stroke="none">3D</text>
    <!-- Tải -->
    <rect x="335" y="96" width="60" height="42" rx="3"/>
    <text x="365" y="121" text-anchor="middle" fill="currentColor" stroke="none">Load</text>
    <line x1="365" y1="75" x2="365" y2="96"/>
    <line x1="365" y1="138" x2="365" y2="160"/>
  </g>
</svg>

> **Question #1: Tính độ sụt áp ngõ ra khi dòng tải thay đổi**
>
> Dùng mô hình tín hiệu nhỏ của diode ($r_d = V_T / I_D$) để tính $\Delta V_{out}$.

> **Answer #1: Tính độ sụt áp ngõ ra khi dòng tải thay đổi**
>
> Điện trở động của mỗi diode tại $I_D = 5\text{ mA}$ là:
>
> $$r_d = \frac{V_T}{I_D} = \frac{26\text{ mV}}{5\text{ mA}} = 5.2\ \Omega$$
>
> Tổng điện trở động của 3 diode nối tiếp là $3r_d = 15.6\ \Omega$.
>
> Vì $R_1 \gg 3r_d$, dòng qua $R_1$ gần như không đổi; nên khi $I_L$ tăng thêm $\Delta I_L = +1\text{ mA}$, dòng qua chuỗi diode giảm $\Delta I_D = -\Delta I_L = -1\text{ mA}$. Do đó:
>
> $$\Delta V_{out} = \Delta I_D \cdot (3r_d) = (-1\text{ mA})(15.6\ \Omega) = -15.6\text{ mV}$$
>
> *(Nếu lấy $V_T = 25\text{ mV}$ thì $r_d = 5\ \Omega$, $3r_d = 15\ \Omega$ và $\Delta V_{out} = -15\text{ mV}$.)*

#### Đề bài

**Bài 3.44 (Razavi, tr. 121 / PDF 122):** Trong mạch ổn áp Fig. 3.43 (bỏ qua tải ở ngõ ra), cho $f_{in} = 60\text{ Hz}$, $C_1 = 100\ \mu\text{F}$, $R_1 = 1000\ \Omega$, điện áp đỉnh thứ cấp biến áp $V_p = 5\text{ V}$ và $V_{D,on} \approx 800\text{ mV}$.
(a) Giả sử dòng qua $R_1$ gần như không đổi, ước lượng biên độ gợn sóng $V_{R,C1}$ trên tụ $C_1$.
(b) Dùng mô hình tín hiệu nhỏ của diode, tính biên độ gợn sóng $V_{R,load}$ tại ngõ ra (trên chuỗi 3 diode).

> **Question #1: Ước lượng độ gợn sóng trên tụ C1**
>
> Tính dòng DC gần đúng qua $R_1$ và suy ra $V_{R,C1}$.

> **Answer #1: Ước lượng độ gợn sóng trên tụ C1**
>
> Điện áp đỉnh trên tụ sau cầu chỉnh lưu toàn kỳ (2 diode dẫn) là:
>
> $$V_{C1,\max} = V_p - 2V_{D,on} = 5 - 2(0.8) = 3.4\text{ V}$$
>
> Điện áp DC trên chuỗi 3 diode xấp xỉ $V_{out} = 3V_{D,on} = 2.4\text{ V}$. Dòng điện gần như không đổi qua $R_1$:
>
> $$I_{R1} \approx \frac{V_{C1,\max} - V_{out}}{R_1} = \frac{3.4 - 2.4}{1000} = 1\text{ mA}$$
>
> Vì là chỉnh lưu toàn kỳ, tụ phóng trong khoảng $T_{in}/2 = 1/(2f_{in})$:
>
> $$V_{R,C1} \approx \frac{I_{R1}}{2 f_{in} C_1} = \frac{10^{-3}}{2 \times 60 \times 100 \times 10^{-6}} \approx 83.33\text{ mV}$$

> **Question #2: Tính độ gợn sóng còn lại trên tải qua mô hình tín hiệu nhỏ**
>
> Vẽ mạch tương đương tín hiệu nhỏ và tính $V_{R,load}$.

> **Answer #2: Tính độ gợn sóng còn lại trên tải qua mô hình tín hiệu nhỏ**
>
> Thay mỗi diode bằng điện trở động $r_d = V_T / I_{R1}$ (tổng 3 diode là $3r_d$), ta được mạch phân áp xoay chiều:
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 380 140" width="380" height="140">
>   <g stroke="currentColor" fill="none" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" font-family="sans-serif" font-size="12">
>     <text x="190" y="18" text-anchor="middle" fill="currentColor" stroke="none" font-weight="bold">Mạch tương đương tín hiệu nhỏ (phân áp gợn sóng)</text>
>     <!-- Nguồn VR,C1 -->
>     <circle cx="65" cy="80" r="17"/>
>     <text x="65" y="78" text-anchor="middle" fill="currentColor" stroke="none" font-size="11">+</text>
>     <text x="65" y="90" text-anchor="middle" fill="currentColor" stroke="none" font-size="11">−</text>
>     <text x="42" y="84" text-anchor="end" fill="currentColor" stroke="none">VR,C1</text>
>     <line x1="65" y1="63" x2="65" y2="42"/>
>     <line x1="65" y1="42" x2="125" y2="42"/>
>     <!-- R1 -->
>     <path d="M125,42 L131,35 L139,49 L147,35 L155,49 L163,35 L169,42"/>
>     <text x="147" y="30" text-anchor="middle" fill="currentColor" stroke="none">R1 = 1 kΩ</text>
>     <line x1="169" y1="42" x2="295" y2="42"/>
>     <!-- 3rd -->
>     <circle cx="240" cy="42" r="2.5" fill="currentColor"/>
>     <line x1="240" y1="42" x2="240" y2="57"/>
>     <path d="M240,57 L247,62 L233,70 L247,78 L233,86 L247,94 L233,102 L240,107"/>
>     <line x1="240" y1="107" x2="240" y2="122"/>
>     <text x="225" y="84" text-anchor="end" fill="currentColor" stroke="none">3rd</text>
>     <!-- Đường mass -->
>     <line x1="65" y1="97" x2="65" y2="122"/>
>     <line x1="65" y1="122" x2="295" y2="122"/>
>     <!-- Ngõ ra -->
>     <circle cx="298" cy="42" r="3"/>
>     <circle cx="298" cy="122" r="3"/>
>     <text x="310" y="84" fill="currentColor" stroke="none">VR,load</text>
>   </g>
> </svg>
>
> Với $V_T = 26\text{ mV}$ và $I_{R1} = 1\text{ mA}$:
>
> $$r_d = \frac{V_T}{I_{R1}} = \frac{26\text{ mV}}{1\text{ mA}} = 26\ \Omega \Rightarrow 3r_d = 78\ \Omega$$
>
> $$V_{R,load} = V_{R,C1} \cdot \frac{3r_d}{R_1 + 3r_d} = 83.33\text{ mV} \times \frac{78}{1000 + 78} \approx 6.03\text{ mV}$$
>
> Độ gợn sóng giảm gần **14 lần** nhờ mạch ổn áp diode.
