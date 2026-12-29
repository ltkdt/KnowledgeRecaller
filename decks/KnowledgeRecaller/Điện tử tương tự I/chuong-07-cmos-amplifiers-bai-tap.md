# Điện tử tương tự I

## Chương 7: Mạch khuếch đại CMOS (CS, CG, Source Follower & Ghép tầng)

*Nguồn bài tập: Fundamentals of Microelectronics – Behzad Razavi, Chapter 7 (tr. 355–371 / PDF 356–372). Quy ước mặc định: $\mu_n C_{ox} = 200\ \mu\text{A/V}^2$, $\mu_p C_{ox} = 100\ \mu\text{A/V}^2$, $\lambda = 0$, $V_{TH,n} = 0.4\text{ V}$, $V_{TH,p} = -0.4\text{ V}$, $V_{DD} = 1.8\text{ V}$.*

### Phân cực mạch khuếch đại MOSFET (Biasing)

#### Đề bài

**Bài 7.2 (Razavi, Fig. 7.40, tr. 355 / PDF 356):** Thiết kế mạch phân cực cầu phân áp như hình vẽ với $R_D = 500\ \Omega$, dòng máng $I_D = 1\text{ mA}$, $W/L = 20/0.18$. Tìm $R_1$ và $R_2$ sao cho trở kháng ngõ vào $Z_{in} = R_1 \parallel R_2$ ít nhất bằng $20\text{ k}\Omega$ (lấy dấu bằng cho $Z_{in} = 20\text{ k}\Omega$).

<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 320 200" width="320" height="200">
  <g stroke="currentColor" fill="none" stroke-width="1.5" stroke-linecap="round" font-family="sans-serif" font-size="12">
    <text x="160" y="18" text-anchor="middle" fill="currentColor" stroke="none" font-weight="bold">Phân cực cầu phân áp (Fig. 7.40)</text>
    <!-- VDD -->
    <line x1="85" y1="38" x2="215" y2="38" stroke-width="2.2"/>
    <text x="222" y="42" fill="currentColor" stroke="none">VDD = 1.8V</text>
    <!-- R1 -->
    <line x1="105" y1="38" x2="105" y2="52"/>
    <path d="M105,52 L111,57 L99,64 L111,71 L99,78 L111,85 L105,90"/>
    <line x1="105" y1="90" x2="105" y2="115"/>
    <text x="93" y="75" text-anchor="end" fill="currentColor" stroke="none">R1</text>
    <!-- R2 -->
    <circle cx="105" cy="115" r="2.5" fill="currentColor"/>
    <line x1="105" y1="115" x2="105" y2="128"/>
    <path d="M105,128 L111,133 L99,140 L111,147 L99,154 L111,161 L105,166"/>
    <line x1="105" y1="166" x2="105" y2="180"/>
    <text x="93" y="150" text-anchor="end" fill="currentColor" stroke="none">R2</text>
    <line x1="93" y1="180" x2="117" y2="180"/><line x1="97" y1="185" x2="113" y2="185"/>
    <!-- RD -->
    <line x1="195" y1="38" x2="195" y2="52"/>
    <path d="M195,52 L201,57 L189,64 L201,71 L189,78 L201,85 L195,90"/>
    <line x1="195" y1="90" x2="195" y2="105"/>
    <text x="206" y="75" fill="currentColor" stroke="none">500 Ω</text>
    <!-- M1 -->
    <line x1="105" y1="115" x2="174" y2="115"/>
    <line x1="174" y1="101" x2="174" y2="129" stroke-width="2.2"/>
    <line x1="174" y1="105" x2="195" y2="105"/>
    <line x1="174" y1="125" x2="195" y2="125"/>
    <text x="205" y="120" fill="currentColor" stroke="none">M1</text>
    <line x1="195" y1="125" x2="195" y2="180"/>
    <line x1="183" y1="180" x2="207" y2="180"/><line x1="187" y1="185" x2="203" y2="185"/>
  </g>
</svg>

> **Question #1: Tính VG, R1 và R2**
>
> Từ $I_D = 1\text{ mA}$ và $Z_{in} = R_1 \parallel R_2 = 20\text{ k}\Omega$, hãy tính $V_G$, $R_1$, $R_2$ và kiểm tra điều kiện bão hòa.

> **Answer #1: Tính VG, R1 và R2**
>
> Tính $V_{GS}$ cần thiết (do $I_G = 0$, $V_S = 0 \Rightarrow V_G = V_{GS}$):
>
> $$I_D = \frac{1}{2}\mu_n C_{ox}\frac{W}{L}(V_{GS}-V_{TH})^2 \Rightarrow V_{GS}-V_{TH} = \sqrt{\frac{2\times 10^{-3}}{200\times 10^{-6}\times(20/0.18)}} = 0.30\text{ V}$$
>
> $$V_G = V_{TH} + 0.30 = 0.70\text{ V}$$
>
> Kiểm tra bão hòa: $V_{DS} = V_{DD} - I_D R_D = 1.8 - 0.5 = 1.3\text{ V} > 0.30\text{ V}$ (bão hòa).
>
> Dùng hệ phương trình $Z_{in} = R_1 \parallel R_2 = 20\text{ k}\Omega$ và $V_G = V_{DD}\frac{R_2}{R_1+R_2} = V_{DD}\frac{Z_{in}}{R_1}$:
>
> $$R_1 = Z_{in}\frac{V_{DD}}{V_G} = 20\text{ k}\Omega \times \frac{1.8}{0.7} \approx 51.43\text{ k}\Omega$$
>
> $$\frac{1}{R_2} = \frac{1}{Z_{in}} - \frac{1}{R_1} \Rightarrow R_2 \approx 32.73\text{ k}\Omega$$

#### Đề bài

**Bài 7.4 (Razavi, Fig. 7.42, tr. 356 / PDF 357):** Mạch phân cực cầu phân áp có điện trở cực nguồn $R_S = 100\ \Omega$, $R_D = 500\ \Omega$ phải tạo sụt áp $V_{RS} = 200\text{ mV}$.
(a) Tính giá trị nhỏ nhất $(W/L)_{\min}$ để $M_1$ vẫn ở vùng bão hòa.
(b) Với $M_1$ ở biên bão hòa, tính $R_1, R_2$ để $Z_{in} = 30\text{ k}\Omega$.

<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 320 220" width="320" height="220">
  <g stroke="currentColor" fill="none" stroke-width="1.5" stroke-linecap="round" font-family="sans-serif" font-size="12">
    <text x="160" y="18" text-anchor="middle" fill="currentColor" stroke="none" font-weight="bold">Phân cực có điện trở nguồn RS (Fig. 7.42)</text>
    <line x1="85" y1="36" x2="215" y2="36" stroke-width="2.2"/>
    <text x="222" y="40" fill="currentColor" stroke="none">VDD = 1.8V</text>
    <line x1="105" y1="36" x2="105" y2="52"/>
    <path d="M105,52 L111,57 L99,64 L111,71 L99,78 L111,85 L105,90"/>
    <line x1="105" y1="90" x2="105" y2="112"/>
    <text x="93" y="75" text-anchor="end" fill="currentColor" stroke="none">R1</text>
    <circle cx="105" cy="112" r="2.5" fill="currentColor"/>
    <line x1="105" y1="112" x2="105" y2="132"/>
    <path d="M105,132 L111,137 L99,144 L111,151 L99,158 L111,165 L105,170"/>
    <line x1="105" y1="170" x2="105" y2="196"/>
    <text x="93" y="154" text-anchor="end" fill="currentColor" stroke="none">R2</text>
    <line x1="93" y1="196" x2="117" y2="196"/><line x1="97" y1="201" x2="113" y2="201"/>
    <!-- RD -->
    <line x1="195" y1="36" x2="195" y2="52"/>
    <path d="M195,52 L201,57 L189,64 L201,71 L189,78 L201,85 L195,90"/>
    <line x1="195" y1="90" x2="195" y2="102"/>
    <text x="206" y="75" fill="currentColor" stroke="none">500 Ω</text>
    <!-- M1 -->
    <line x1="105" y1="112" x2="174" y2="112"/>
    <line x1="174" y1="98" x2="174" y2="126" stroke-width="2.2"/>
    <line x1="174" y1="102" x2="195" y2="102"/>
    <line x1="174" y1="122" x2="195" y2="122"/>
    <text x="205" y="116" fill="currentColor" stroke="none">M1</text>
    <!-- RS -->
    <line x1="195" y1="122" x2="195" y2="140"/>
    <path d="M195,140 L201,145 L189,152 L201,159 L189,166 L201,173 L195,178"/>
    <line x1="195" y1="178" x2="195" y2="196"/>
    <text x="206" y="162" fill="currentColor" stroke="none">RS = 100 Ω</text>
    <line x1="183" y1="196" x2="207" y2="196"/><line x1="187" y1="201" x2="203" y2="201"/>
  </g>
</svg>

> **Question #1: Tìm (W/L) nhỏ nhất để M1 bão hòa**
>
> Từ $V_{RS} = 0.2\text{ V}$, tính $I_D$, $V_{DS}$ và suy ra $(W/L)_{\min}$.

> **Answer #1: Tìm (W/L) nhỏ nhất để M1 bão hòa**
>
> $$I_D = \frac{V_{RS}}{R_S} = \frac{0.2}{100} = 2\text{ mA}$$
>
> $$V_{DS} = V_{DD} - I_D(R_D + R_S) = 1.8 - 2\times 10^{-3}\times 600 = 0.6\text{ V}$$
>
> Điều kiện bão hòa $V_{GS} - V_{TH} \le V_{DS} = 0.6\text{ V}$. Vì $I_D = \frac{1}{2}\mu_n C_{ox}(W/L)(V_{GS}-V_{TH})^2$, giá trị $W/L$ nhỏ nhất ứng với $V_{GS}-V_{TH} = 0.6\text{ V}$:
>
> $$\left(\frac{W}{L}\right)_{\min} = \frac{2I_D}{\mu_n C_{ox} V_{DS}^2} = \frac{2\times 2\times 10^{-3}}{200\times 10^{-6}\times 0.6^2} \approx 55.56$$

> **Question #2: Tính R1 và R2 để Zin = 30 kΩ**
>
> Với $M_1$ ở biên bão hòa ($V_{GS}-V_{TH} = 0.6\text{ V}$), tính $V_G$, $R_1$, $R_2$.

> **Answer #2: Tính R1 và R2 để Zin = 30 kΩ**
>
> $$V_G = V_S + V_{GS} = 0.2 + (0.4 + 0.6) = 1.2\text{ V}$$
>
> $$R_1 = Z_{in}\frac{V_{DD}}{V_G} = 30\text{ k}\Omega \times \frac{1.8}{1.2} = 45\text{ k}\Omega$$
>
> $$\frac{1}{R_2} = \frac{1}{30\text{ k}\Omega} - \frac{1}{45\text{ k}\Omega} \Rightarrow R_2 = 90\text{ k}\Omega$$

#### Đề bài

**Bài 7.6 (Razavi, Fig. 7.44, tr. 356 / PDF 357):** Mạch tự phân cực (self-biased) có $R_G$ nối từ cực D về cực G. Thiết kế cho $I_D = 1\text{ mA}$ và hỗ dẫn $g_m = 1/(100\ \Omega) = 10\text{ mS}$. Tính giá trị $R_D$ cần thiết.

<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 280 185" width="280" height="185">
  <g stroke="currentColor" fill="none" stroke-width="1.5" stroke-linecap="round" font-family="sans-serif" font-size="12">
    <text x="140" y="18" text-anchor="middle" fill="currentColor" stroke="none" font-weight="bold">Mạch self-biased (Fig. 7.44)</text>
    <line x1="130" y1="36" x2="180" y2="36" stroke-width="2.2"/>
    <text x="188" y="40" fill="currentColor" stroke="none">VDD = 1.8V</text>
    <line x1="155" y1="36" x2="155" y2="50"/>
    <path d="M155,50 L161,55 L149,62 L161,69 L149,76 L161,83 L155,88"/>
    <line x1="155" y1="88" x2="155" y2="112"/>
    <text x="167" y="72" fill="currentColor" stroke="none">RD</text>
    <!-- RG hồi tiếp G-D -->
    <circle cx="155" cy="96" r="2.5" fill="currentColor"/>
    <line x1="155" y1="96" x2="115" y2="96"/>
    <path d="M115,96 L110,90 L103,102 L96,90 L89,102 L82,90 L77,96"/>
    <line x1="77" y1="96" x2="62" y2="96"/>
    <line x1="62" y1="96" x2="62" y2="122"/>
    <line x1="62" y1="122" x2="134" y2="122"/>
    <text x="96" y="83" text-anchor="middle" fill="currentColor" stroke="none">RG</text>
    <!-- M1 -->
    <line x1="134" y1="108" x2="134" y2="136" stroke-width="2.2"/>
    <line x1="134" y1="112" x2="155" y2="112"/>
    <line x1="134" y1="132" x2="155" y2="132"/>
    <text x="166" y="126" fill="currentColor" stroke="none">M1</text>
    <line x1="155" y1="132" x2="155" y2="162"/>
    <line x1="143" y1="162" x2="167" y2="162"/><line x1="147" y1="167" x2="163" y2="167"/>
  </g>
</svg>

> **Question #1: Tính điện trở RD**
>
> Lợi dụng tính chất $I_G = 0 \Rightarrow V_{GS} = V_{DS}$ để tìm $R_D$.

> **Answer #1: Tính điện trở RD**
>
> Từ công thức hỗ dẫn:
>
> $$g_m = \frac{2I_D}{V_{GS}-V_{TH}} \Rightarrow V_{GS}-V_{TH} = \frac{2\times 10^{-3}}{10\times 10^{-3}} = 0.20\text{ V}$$
>
> Vì $I_G = 0$ nên không có sụt áp trên $R_G$, suy ra $V_{DS} = V_{GS} = 0.4 + 0.2 = 0.60\text{ V}$ (luôn bão hòa). Do đó:
>
> $$R_D = \frac{V_{DD} - V_{DS}}{I_D} = \frac{1.8 - 0.6}{1\times 10^{-3}} = 1.2\text{ k}\Omega$$

#### Đề bài

**Bài 7.7 (Razavi, Fig. 7.45, tr. 356 / PDF 357):** Thiết kế mạch tự phân cực dùng cầu phân áp $R_1, R_2$ nối từ cực máng D về đất với $R_D = 2\text{ k}\Omega$, $I_D = 0.5\text{ mA}$, $W/L = 50/0.18$. Biết dòng chảy qua nhánh $R_1, R_2$ bằng $1/10$ của $I_D$. Tính $R_1$ và $R_2$.

<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 300 205" width="300" height="205">
  <g stroke="currentColor" fill="none" stroke-width="1.5" stroke-linecap="round" font-family="sans-serif" font-size="12">
    <text x="150" y="18" text-anchor="middle" fill="currentColor" stroke="none" font-weight="bold">Self-biased với cầu phân áp từ D (Fig. 7.45)</text>
    <line x1="150" y1="36" x2="205" y2="36" stroke-width="2.2"/>
    <text x="212" y="40" fill="currentColor" stroke="none">1.8V</text>
    <line x1="175" y1="36" x2="175" y2="50"/>
    <path d="M175,50 L181,55 L169,62 L181,69 L169,76 L181,83 L175,88"/>
    <line x1="175" y1="88" x2="175" y2="112"/>
    <text x="187" y="72" fill="currentColor" stroke="none">2 kΩ</text>
    <!-- Cầu R1 R2 từ nút D -->
    <circle cx="175" cy="94" r="2.5" fill="currentColor"/>
    <line x1="175" y1="94" x2="128" y2="94"/>
    <path d="M128,94 L123,88 L116,100 L109,88 L102,100 L95,88 L90,94"/>
    <line x1="90" y1="94" x2="82" y2="94"/>
    <line x1="82" y1="94" x2="82" y2="122"/>
    <text x="109" y="81" text-anchor="middle" fill="currentColor" stroke="none">R1</text>
    <circle cx="82" cy="122" r="2.5" fill="currentColor"/>
    <line x1="82" y1="122" x2="154" y2="122"/>
    <line x1="82" y1="122" x2="82" y2="136"/>
    <path d="M82,136 L88,141 L76,148 L88,155 L76,162 L88,169 L82,174"/>
    <line x1="82" y1="174" x2="82" y2="184"/>
    <line x1="70" y1="184" x2="94" y2="184"/><line x1="74" y1="189" x2="90" y2="189"/>
    <text x="69" y="158" text-anchor="end" fill="currentColor" stroke="none">R2</text>
    <!-- M1 -->
    <line x1="154" y1="108" x2="154" y2="136" stroke-width="2.2"/>
    <line x1="154" y1="112" x2="175" y2="112"/>
    <line x1="154" y1="132" x2="175" y2="132"/>
    <text x="186" y="126" fill="currentColor" stroke="none">M1</text>
    <line x1="175" y1="132" x2="175" y2="184"/>
    <line x1="163" y1="184" x2="187" y2="184"/><line x1="167" y1="189" x2="183" y2="189"/>
  </g>
</svg>

> **Question #1: Tính R1 và R2**
>
> Tính $V_{GS}$, $V_D$ và suy ra $R_1, R_2$ khi $I_{R1} = I_{R2} = 0.1 I_D = 50\ \mu\text{A}$.

> **Answer #1: Tính R1 và R2**
>
> Tính $V_{GS}$:
>
> $$V_{GS}-V_{TH} = \sqrt{\frac{2\times 0.5\times 10^{-3}}{200\times 10^{-6}\times(50/0.18)}} \approx 0.1342\text{ V} \Rightarrow V_{GS} \approx 0.534\text{ V}$$
>
> Điện áp cực máng (bỏ qua dòng nhỏ qua $R_1$ so với $I_D$ khi tính $V_D$):
>
> $$V_D \approx V_{DD} - I_D R_D = 1.8 - 0.5\times 10^{-3}\times 2000 = 0.80\text{ V}$$
>
> Với $I_{R1} = I_{R2} = 50\ \mu\text{A}$:
>
> $$R_2 = \frac{V_{GS}}{I_{R2}} = \frac{0.5342}{50\times 10^{-6}} \approx 10.68\text{ k}\Omega, \quad R_1 = \frac{V_D - V_{GS}}{I_{R1}} = \frac{0.80 - 0.5342}{50\times 10^{-6}} \approx 5.32\text{ k}\Omega$$

### Tầng khuếch đại Common-Source (CS)

#### Đề bài

**Bài 7.20 (Razavi, Fig. 7.56, tr. 360 / PDF 361):** Tầng CS dùng tải nguồn dòng PMOS $M_2$ cần đạt độ lợi áp $|A_v| = 10$ tại dòng phân cực $I_D = 0.5\text{ mA}$. Cho $\lambda_1 = 0.1\text{ V}^{-1}$, $\lambda_2 = 0.15\text{ V}^{-1}$.
(a) Tính $(W/L)_1$.
(b) Nếu $(W/L)_2 = 20/0.18$, tính điện áp phân cực $V_b$.

<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 280 215" width="280" height="215">
  <g stroke="currentColor" fill="none" stroke-width="1.5" stroke-linecap="round" font-family="sans-serif" font-size="12">
    <text x="140" y="18" text-anchor="middle" fill="currentColor" stroke="none" font-weight="bold">CS với tải nguồn dòng PMOS (Fig. 7.56)</text>
    <line x1="120" y1="36" x2="175" y2="36" stroke-width="2.2"/>
    <text x="182" y="40" fill="currentColor" stroke="none">VDD = 1.8V</text>
    <!-- PMOS M2 -->
    <line x1="145" y1="36" x2="145" y2="56"/>
    <line x1="124" y1="56" x2="145" y2="56"/>
    <line x1="124" y1="76" x2="145" y2="76"/>
    <line x1="124" y1="52" x2="124" y2="80" stroke-width="2.2"/>
    <line x1="92" y1="66" x2="124" y2="66"/>
    <circle cx="89" cy="66" r="2.8" fill="currentColor"/>
    <text x="80" y="70" text-anchor="end" fill="currentColor" stroke="none">Vb</text>
    <text x="155" y="70" fill="currentColor" stroke="none">M2 (PMOS)</text>
    <!-- Nút Vout -->
    <line x1="145" y1="76" x2="145" y2="126"/>
    <circle cx="145" cy="101" r="2.5" fill="currentColor"/>
    <line x1="145" y1="101" x2="195" y2="101"/>
    <circle cx="198" cy="101" r="3"/>
    <text x="206" y="105" fill="currentColor" stroke="none">Vout</text>
    <!-- NMOS M1 -->
    <line x1="124" y1="122" x2="124" y2="150" stroke-width="2.2"/>
    <line x1="124" y1="126" x2="145" y2="126"/>
    <line x1="124" y1="146" x2="145" y2="146"/>
    <line x1="92" y1="136" x2="124" y2="136"/>
    <circle cx="89" cy="136" r="3"/>
    <text x="80" y="140" text-anchor="end" fill="currentColor" stroke="none">Vin</text>
    <text x="155" y="140" fill="currentColor" stroke="none">M1 (NMOS)</text>
    <line x1="145" y1="146" x2="145" y2="184"/>
    <line x1="133" y1="184" x2="157" y2="184"/><line x1="137" y1="189" x2="153" y2="189"/>
  </g>
</svg>

> **Question #1: Vẽ mô hình tín hiệu nhỏ và tính (W/L)1**
>
> Vẽ mạch tương đương xoay chiều và tính $r_{O1}, r_{O2}, g_{m1}, (W/L)_1$.

> **Answer #1: Vẽ mô hình tín hiệu nhỏ và tính (W/L)1**
>
> Trong chế độ AC, cực G của $M_2$ nối đất ($v_{gs2} = 0$) nên $M_2$ chỉ đóng vai trò điện trở $r_{O2}$ song song $r_{O1}$:
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 380 130" width="380" height="130">
>   <g stroke="currentColor" fill="none" stroke-width="1.5" font-family="sans-serif" font-size="11">
>     <text x="190" y="16" text-anchor="middle" fill="currentColor" stroke="none" font-weight="bold">Mạch tương đương AC – CS tải nguồn dòng</text>
>     <circle cx="52" cy="48" r="2.8"/><text x="44" y="52" text-anchor="end" fill="currentColor" stroke="none">vin</text>
>     <line x1="55" y1="48" x2="90" y2="48"/>
>     <text x="98" y="68" fill="currentColor" stroke="none">+ vgs1 −</text>
>     <!-- gm1 vgs1 -->
>     <line x1="175" y1="48" x2="310" y2="48"/>
>     <line x1="175" y1="48" x2="175" y2="62"/>
>     <circle cx="175" cy="76" r="14"/>
>     <line x1="175" y1="67" x2="175" y2="82"/><polygon points="175,86 172,80 178,80" fill="currentColor"/>
>     <line x1="175" y1="90" x2="175" y2="108"/>
>     <text x="194" y="80" fill="currentColor" stroke="none">gm1·vgs1</text>
>     <!-- rO1 -->
>     <line x1="255" y1="48" x2="255" y2="58"/>
>     <path d="M255,58 L261,63 L249,70 L261,77 L249,84 L261,91 L255,96"/>
>     <line x1="255" y1="96" x2="255" y2="108"/>
>     <text x="263" y="80" fill="currentColor" stroke="none">rO1</text>
>     <!-- rO2 -->
>     <line x1="305" y1="48" x2="305" y2="58"/>
>     <path d="M305,58 L311,63 L299,70 L311,77 L299,84 L311,91 L305,96"/>
>     <line x1="305" y1="96" x2="305" y2="108"/>
>     <text x="313" y="80" fill="currentColor" stroke="none">rO2</text>
>     <circle cx="332" cy="48" r="2.8"/><text x="340" y="52" fill="currentColor" stroke="none">vout</text>
>     <line x1="305" y1="48" x2="329" y2="48"/>
>     <line x1="90" y1="108" x2="305" y2="108"/>
>     <line x1="195" y1="108" x2="195" y2="118"/><line x1="184" y1="118" x2="206" y2="118"/>
>   </g>
> </svg>
>
> $$r_{O1} = \frac{1}{\lambda_1 I_D} = \frac{1}{0.1 \times 0.5\times 10^{-3}} = 20\text{ k}\Omega, \quad r_{O2} = \frac{1}{0.15\times 0.5\times 10^{-3}} = 13.33\text{ k}\Omega$$
>
> $$r_{O1} \parallel r_{O2} = \frac{20 \times 13.33}{20 + 13.33} = 8\text{ k}\Omega$$
>
> $$|A_v| = g_{m1}(r_{O1}\parallel r_{O2}) = 10 \Rightarrow g_{m1} = \frac{10}{8\text{ k}\Omega} = 1.25\text{ mS}$$
>
> $$\left(\frac{W}{L}\right)_1 = \frac{g_{m1}^2}{2\mu_n C_{ox} I_D} = \frac{(1.25\times 10^{-3})^2}{2\times 200\times 10^{-6}\times 0.5\times 10^{-3}} \approx 7.81$$

> **Question #2: Tính điện áp phân cực Vb cho PMOS M2**
>
> Với $(W/L)_2 = 20/0.18$ và $\mu_p C_{ox} = 100\ \mu\text{A/V}^2$, tính $V_b$.

> **Answer #2: Tính điện áp phân cực Vb cho PMOS M2**
>
> $$|V_{GS2} - V_{TH,p}| = \sqrt{\frac{2 I_D}{\mu_p C_{ox}(W/L)_2}} = \sqrt{\frac{2\times 0.5\times 10^{-3}}{100\times 10^{-6}\times(20/0.18)}} = 0.30\text{ V}$$
>
> Vì cực S của PMOS nối lên $V_{DD} = 1.8\text{ V}$:
>
> $$V_b = V_{DD} - (|V_{TH,p}| + |V_{GS2}-V_{TH,p}|) = 1.8 - (0.4 + 0.3) = 1.1\text{ V}$$

#### Đề bài

**Bài 7.25 (Razavi, Fig. 7.59, tr. 360 / PDF 361):** Thiết kế tầng CS dùng tải PMOS mắc diode ($M_2$) để đạt độ lợi áp $|A_v| = 3$. Biết $(W/L)_1 = 20/0.18$ và $\lambda = 0$. Tính $(W/L)_2$.

<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 280 205" width="280" height="205">
  <g stroke="currentColor" fill="none" stroke-width="1.5" stroke-linecap="round" font-family="sans-serif" font-size="12">
    <text x="140" y="18" text-anchor="middle" fill="currentColor" stroke="none" font-weight="bold">CS tải PMOS diode-connected (Fig. 7.59)</text>
    <line x1="120" y1="36" x2="175" y2="36" stroke-width="2.2"/>
    <text x="182" y="40" fill="currentColor" stroke="none">VDD</text>
    <!-- PMOS diode-connected M2 -->
    <line x1="145" y1="36" x2="145" y2="54"/>
    <line x1="124" y1="54" x2="145" y2="54"/>
    <line x1="124" y1="74" x2="145" y2="74"/>
    <line x1="124" y1="50" x2="124" y2="78" stroke-width="2.2"/>
    <path d="M124,64 L108,64 L108,86 L145,86"/>
    <text x="155" y="68" fill="currentColor" stroke="none">M2 (PMOS)</text>
    <line x1="145" y1="74" x2="145" y2="122"/>
    <circle cx="145" cy="98" r="2.5" fill="currentColor"/>
    <line x1="145" y1="98" x2="195" y2="98"/>
    <circle cx="198" cy="98" r="3"/>
    <text x="206" y="102" fill="currentColor" stroke="none">Vout</text>
    <!-- NMOS M1 -->
    <line x1="124" y1="118" x2="124" y2="146" stroke-width="2.2"/>
    <line x1="124" y1="122" x2="145" y2="122"/>
    <line x1="124" y1="142" x2="145" y2="142"/>
    <line x1="92" y1="132" x2="124" y2="132"/>
    <circle cx="89" cy="132" r="3"/>
    <text x="80" y="136" text-anchor="end" fill="currentColor" stroke="none">Vin</text>
    <text x="155" y="136" fill="currentColor" stroke="none">M1 (NMOS)</text>
    <line x1="145" y1="142" x2="145" y2="176"/>
    <line x1="133" y1="176" x2="157" y2="176"/><line x1="137" y1="181" x2="153" y2="181"/>
  </g>
</svg>

> **Question #1: Tính (W/L)2 theo tỷ số độ lợi**
>
> Viết công thức $A_v$ của tầng CS tải diode-connected và tìm $(W/L)_2$.

> **Answer #1: Tính (W/L)2 theo tỷ số độ lợi**
>
> Tải diode $M_2$ có điện trở xoay chiều $R_{load} = 1/g_{m2}$. Vì cùng dòng $I_D$ chảy qua $M_1$ và $M_2$:
>
> $$A_v = -\frac{g_{m1}}{g_{m2}} = -\sqrt{\frac{\mu_n C_{ox}(W/L)_1}{\mu_p C_{ox}(W/L)_2}}$$
>
> Bình phương hai vế với $|A_v| = 3$, $\mu_n C_{ox} = 2\mu_p C_{ox}$:
>
> $$9 = \frac{2 \times (W/L)_1}{(W/L)_2} \Rightarrow \left(\frac{W}{L}\right)_2 = \frac{2 \times (20/0.18)}{9} \approx 24.69$$

#### Đề bài

**Bài 7.30 & 7.31 (Razavi, Fig. 7.61, tr. 361 / PDF 362):** Tầng CS có hồi tiếp cực nguồn (degeneration) $R_S$.
- **Bài 7.30 ($\lambda = 0$):** Cần $|A_v| = 4$ tại $I_D = 1\text{ mA}$, sụt áp $V_{RS} = 200\text{ mV}$ ($R_S = 200\ \Omega$). (a) Nếu $R_D = 1\text{ k}\Omega$, tìm $W/L$ và kiểm tra bão hòa. (b) Nếu $W/L = 50/0.18$, tìm $R_D$ và kiểm tra bão hòa.
- **Bài 7.31 ($\lambda > 0$):** Với $g_m r_O \gg 1$, tìm biểu thức độ lợi $A_v$.

<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 260 205" width="260" height="205">
  <g stroke="currentColor" fill="none" stroke-width="1.5" stroke-linecap="round" font-family="sans-serif" font-size="12">
    <text x="130" y="18" text-anchor="middle" fill="currentColor" stroke="none" font-weight="bold">CS có hồi tiếp cực nguồn RS (Fig. 7.61)</text>
    <line x1="110" y1="34" x2="160" y2="34" stroke-width="2.2"/>
    <text x="166" y="38" fill="currentColor" stroke="none">VDD = 1.8V</text>
    <path d="M135,34 L135,44 L141,49 L129,56 L141,63 L129,70 L135,75 L135,96"/>
    <text x="148" y="64" fill="currentColor" stroke="none">RD</text>
    <circle cx="135" cy="86" r="2.5" fill="currentColor"/>
    <line x1="135" y1="86" x2="188" y2="86"/>
    <circle cx="191" cy="86" r="3"/>
    <text x="199" y="90" fill="currentColor" stroke="none">Vout</text>
    <line x1="114" y1="92" x2="114" y2="120" stroke-width="2.2"/>
    <line x1="114" y1="96" x2="135" y2="96"/>
    <line x1="114" y1="116" x2="135" y2="116"/>
    <line x1="80" y1="106" x2="114" y2="106"/>
    <circle cx="77" cy="106" r="3"/>
    <text x="68" y="110" text-anchor="end" fill="currentColor" stroke="none">Vin</text>
    <text x="146" y="110" fill="currentColor" stroke="none">M1</text>
    <path d="M135,116 L135,132 L141,137 L129,144 L141,151 L129,158 L135,163 L135,178"/>
    <text x="148" y="150" fill="currentColor" stroke="none">RS</text>
    <line x1="123" y1="178" x2="147" y2="178"/><line x1="127" y1="183" x2="143" y2="183"/>
  </g>
</svg>

> **Question #1: Bài 7.30(a) và (b) – Degenerated CS khi λ = 0**
>
> Dùng công thức $A_v = -\frac{R_D}{1/g_m + R_S}$ để giải (a), (b) và kiểm tra bão hòa.

> **Answer #1: Bài 7.30(a) và (b) – Degenerated CS khi λ = 0**
>
> **(a) Với $R_D = 1\text{ k}\Omega$:**
>
> $$\frac{1000}{1/g_m + 200} = 4 \Rightarrow \frac{1}{g_m} = 50\ \Omega \Rightarrow g_m = 20\text{ mS}$$
>
> $$\frac{W}{L} = \frac{g_m^2}{2\mu_n C_{ox} I_D} = \frac{(0.02)^2}{2\times 200\times 10^{-6}\times 10^{-3}} = 1000$$
>
> Kiểm tra bão hòa: $V_{ov} = \frac{2I_D}{g_m} = 0.1\text{ V}$; $V_{DS} = 1.8 - 1 - 0.2 = 0.6\text{ V} > 0.1\text{ V}$ $\Rightarrow$ **có bão hòa**.
>
> **(b) Với $W/L = 50/0.18$:**
>
> $$g_m = \sqrt{2\times 200\times 10^{-6}\times \frac{50}{0.18}\times 10^{-3}} \approx 10.54\text{ mS} \Rightarrow \frac{1}{g_m} \approx 94.9\ \Omega$$
>
> $$R_D = 4(94.9 + 200) \approx 1179.5\ \Omega$$
>
> Kiểm tra bão hòa: $V_{ov} = \frac{2\times 10^{-3}}{10.54\times 10^{-3}} = 0.19\text{ V}$; $V_{DS} = 1.8 - 1.18 - 0.2 = 0.42\text{ V} > 0.19\text{ V}$ $\Rightarrow$ **có bão hòa**.

> **Question #2: Bài 7.31 – Biểu thức Av của CS degeneration khi λ > 0**
>
> Viết công thức chính xác và rút gọn khi $g_m r_O \gg 1$.

> **Answer #2: Bài 7.31 – Biểu thức Av của CS degeneration khi λ > 0**
>
> Theo phân tích tín hiệu nhỏ có $r_O$, độ lợi của tầng CS có điện trở nguồn $R_S$:
>
> $$A_v = -\frac{g_m r_O R_D}{R_D + r_O + (1 + g_m r_O) R_S}$$
>
> Khi $g_m r_O \gg 1$, ta chia tử và mẫu cho $g_m r_O$:
>
> $$A_v \approx -\frac{R_D}{\frac{1}{g_m}\left(1 + \frac{R_D}{r_O}\right) + R_S}$$
>
> (Nếu $r_O \gg R_D$ thì quay về $-\frac{R_D}{1/g_m + R_S}$.)

#### Đề bài

**Bài 7.38 (Razavi, Fig. 7.67, tr. 362 & Fig. tr. 364 / PDF 363 & 365):** Tầng CS dùng nguồn dòng $I_1 = 1\text{ mA}$ phân cực ở cực S, tụ bypass $C_1$ rất lớn và điện trở $R_1$ nối từ $V_{DD}$ đến cực G. Giả sử $\lambda = 0$, $V_{DD} = 1.8\text{ V}$.
(a) Tìm giá trị lớn nhất của $R_D$ để $M_1$ vẫn ở vùng bão hòa.
(b) Với $R_{D,\max}$ đó, tìm $W/L$ để $|A_v| = 5$.

<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 320 205" width="320" height="205">
  <g stroke="currentColor" fill="none" stroke-width="1.5" stroke-linecap="round" font-family="sans-serif" font-size="12">
    <text x="160" y="18" text-anchor="middle" fill="currentColor" stroke="none" font-weight="bold">CS phân cực bằng nguồn dòng I1 (Fig. 7.67)</text>
    <line x1="115" y1="34" x2="215" y2="34" stroke-width="2.2"/>
    <text x="222" y="38" fill="currentColor" stroke="none">VDD = 1.8V</text>
    <!-- R1 -->
    <path d="M135,34 L135,48 L141,53 L129,60 L141,67 L129,74 L135,79 L135,104"/>
    <text x="122" y="66" text-anchor="end" fill="currentColor" stroke="none">R1</text>
    <!-- C1 input -->
    <circle cx="52" cy="104" r="2.8"/><text x="44" y="108" text-anchor="end" fill="currentColor" stroke="none">Vin</text>
    <line x1="55" y1="104" x2="88" y2="104"/>
    <line x1="88" y1="93" x2="88" y2="115"/><line x1="95" y1="93" x2="95" y2="115"/>
    <text x="91" y="88" text-anchor="middle" fill="currentColor" stroke="none">C1</text>
    <line x1="95" y1="104" x2="174" y2="104"/>
    <circle cx="135" cy="104" r="2.5" fill="currentColor"/>
    <!-- RD -->
    <path d="M195,34 L195,48 L201,53 L189,60 L201,67 L189,74 L195,79 L195,94"/>
    <text x="206" y="66" fill="currentColor" stroke="none">RD</text>
    <circle cx="195" cy="86" r="2.5" fill="currentColor"/>
    <line x1="195" y1="86" x2="245" y2="86"/>
    <circle cx="248" cy="86" r="3"/><text x="256" y="90" fill="currentColor" stroke="none">Vout</text>
    <!-- M1 -->
    <line x1="174" y1="90" x2="174" y2="118" stroke-width="2.2"/>
    <line x1="174" y1="94" x2="195" y2="94"/><line x1="174" y1="114" x2="195" y2="114"/>
    <text x="204" y="110" fill="currentColor" stroke="none">M1</text>
    <!-- I1 song song C1 -->
    <line x1="195" y1="114" x2="195" y2="132"/>
    <circle cx="195" cy="132" r="2.5" fill="currentColor"/>
    <circle cx="195" cy="152" r="12"/>
    <line x1="195" y1="144" x2="195" y2="158"/><polygon points="195,161 192,155 198,155" fill="currentColor"/>
    <text x="178" y="156" text-anchor="end" fill="currentColor" stroke="none">I1</text>
    <line x1="195" y1="164" x2="195" y2="180"/>
    <line x1="195" y1="132" x2="242" y2="132"/>
    <line x1="242" y1="132" x2="242" y2="148"/>
    <line x1="231" y1="148" x2="253" y2="148"/><line x1="231" y1="155" x2="253" y2="155"/>
    <line x1="242" y1="155" x2="242" y2="180"/>
    <text x="257" y="155" fill="currentColor" stroke="none">C1</text>
    <line x1="183" y1="180" x2="207" y2="180"/><line x1="230" y1="180" x2="254" y2="180"/>
  </g>
</svg>

> **Question #1: Tìm RD,max và W/L**
>
> Tìm $R_{D,\max}$ từ điều kiện bão hòa của $M_1$, rồi tìm $W/L$ để $|A_v| = 5$.

> **Answer #1: Tìm RD,max và W/L**
>
> **(a)** Vì $I_G = 0$, cực G có điện áp DC là $V_G = V_{DD} = 1.8\text{ V}$. Để $M_1$ bão hòa:
>
> $$V_D \ge V_G - V_{TH} \Rightarrow V_{DD} - I_1 R_D \ge V_{DD} - V_{TH} \Rightarrow R_D \le \frac{V_{TH}}{I_1} = \frac{0.4}{10^{-3}} = 400\ \Omega$$
>
> **(b)** Trong chế độ AC, tụ bypass nối đất cực S nên mạch là tầng CS thuần với $|A_v| = g_m R_D$:
>
> $$g_m = \frac{5}{400} = 12.5\text{ mS} \Rightarrow \frac{W}{L} = \frac{g_m^2}{2\mu_n C_{ox} I_1} = \frac{(12.5\times 10^{-3})^2}{2\times 200\times 10^{-6}\times 10^{-3}} \approx 390.6$$

#### Đề bài

**Bài 7.62 (Razavi, Fig. 7.84, tr. 368–369 / PDF 369–370):** Thiết kế tầng CS như hình vẽ đạt $|A_v| = 6$, công suất tiêu thụ $P = 2\text{ mW}$, trở kháng vào $Z_{in} = 20\text{ k}\Omega$, $M_1$ cách vùng triode $200\text{ mV}$ ($V_{DS} - V_{ov} = 0.2\text{ V}$). Chọn $C_1, C_S$ sao cho dung kháng không đáng kể ở $f = 1\text{ MHz}$ ($\lambda = 0$).

<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 320 205" width="320" height="205">
  <g stroke="currentColor" fill="none" stroke-width="1.5" stroke-linecap="round" font-family="sans-serif" font-size="12">
    <text x="160" y="18" text-anchor="middle" fill="currentColor" stroke="none" font-weight="bold">Thiết kế tầng CS hoàn chỉnh (Fig. 7.84)</text>
    <line x1="115" y1="34" x2="215" y2="34" stroke-width="2.2"/>
    <text x="222" y="38" fill="currentColor" stroke="none">VDD = 1.8V</text>
    <path d="M135,34 L135,48 L141,53 L129,60 L141,67 L129,74 L135,79 L135,104"/>
    <text x="122" y="66" text-anchor="end" fill="currentColor" stroke="none">R1</text>
    <circle cx="52" cy="104" r="2.8"/><text x="44" y="108" text-anchor="end" fill="currentColor" stroke="none">Vin</text>
    <line x1="55" y1="104" x2="88" y2="104"/>
    <line x1="88" y1="93" x2="88" y2="115"/><line x1="95" y1="93" x2="95" y2="115"/>
    <text x="91" y="88" text-anchor="middle" fill="currentColor" stroke="none">C1</text>
    <line x1="95" y1="104" x2="174" y2="104"/>
    <circle cx="135" cy="104" r="2.5" fill="currentColor"/>
    <path d="M195,34 L195,48 L201,53 L189,60 L201,67 L189,74 L195,79 L195,94"/>
    <text x="206" y="66" fill="currentColor" stroke="none">RD</text>
    <circle cx="195" cy="86" r="2.5" fill="currentColor"/>
    <line x1="195" y1="86" x2="245" y2="86"/>
    <circle cx="248" cy="86" r="3"/><text x="256" y="90" fill="currentColor" stroke="none">Vout</text>
    <line x1="174" y1="90" x2="174" y2="118" stroke-width="2.2"/>
    <line x1="174" y1="94" x2="195" y2="94"/><line x1="174" y1="114" x2="195" y2="114"/>
    <text x="204" y="110" fill="currentColor" stroke="none">M1</text>
    <!-- RS song song CS -->
    <line x1="195" y1="114" x2="195" y2="132"/>
    <circle cx="195" cy="132" r="2.5" fill="currentColor"/>
    <path d="M195,132 L195,140 L201,145 L189,152 L201,159 L189,166 L195,171 L195,180"/>
    <text x="182" y="156" text-anchor="end" fill="currentColor" stroke="none">RS</text>
    <line x1="195" y1="132" x2="242" y2="132"/>
    <line x1="242" y1="132" x2="242" y2="148"/>
    <line x1="231" y1="148" x2="253" y2="148"/><line x1="231" y1="155" x2="253" y2="155"/>
    <line x1="242" y1="155" x2="242" y2="180"/>
    <text x="257" y="155" fill="currentColor" stroke="none">CS</text>
    <line x1="183" y1="180" x2="207" y2="180"/><line x1="230" y1="180" x2="254" y2="180"/>
  </g>
</svg>

> **Question #1: Thiết kế R1, RD, RS, W/L**
>
> Tìm các thông số DC và AC để thỏa mãn đồng thời $P = 2\text{ mW}$, $|A_v| = 6$, $Z_{in} = 20\text{ k}\Omega$ và biên độ cách triode $200\text{ mV}$.

> **Answer #1: Thiết kế R1, RD, RS, W/L**
>
> - $Z_{in} = R_1 = 20\text{ k}\Omega$ (vì $I_G = 0$, $V_G = V_{DD} = 1.8\text{ V}$).
> - Dòng tĩnh: $I_D = \frac{P}{V_{DD}} = \frac{2\text{ mW}}{1.8\text{ V}} \approx 1.111\text{ mA}$.
> - Điều kiện cách vùng triode $0.2\text{ V}$: $V_D = V_G - V_{TH} + 0.2 = 1.8 - 0.4 + 0.2 = 1.6\text{ V}$. Do đó:
>
> $$R_D = \frac{V_{DD} - V_D}{I_D} = \frac{0.2}{1.111\times 10^{-3}} = 180\ \Omega$$
>
> - Vì $C_S$ bypass cực nguồn: $|A_v| = g_m R_D = 6 \Rightarrow g_m = \frac{6}{180} = 33.33\text{ mS}$.
> - Từ $g_m$: $V_{ov} = \frac{2I_D}{g_m} = 66.7\text{ mV}$ và $\frac{W}{L} = \frac{g_m^2}{2\mu_n C_{ox} I_D} = 2500$.
> - $V_S = V_G - V_{TH} - V_{ov} = 1.8 - 0.4 - 0.0667 = 1.333\text{ V} \Rightarrow R_S = \frac{V_S}{I_D} = 1.2\text{ k}\Omega$.

> **Question #2: Chọn giá trị tụ C1 và CS tại 1 MHz**
>
> Nêu điều kiện chọn $C_1$ và $C_S$ để dung kháng nhỏ hơn 10 lần trở kháng nhìn thấy tại nút tương ứng.

> **Answer #2: Chọn giá trị tụ C1 và CS tại 1 MHz**
>
> - Tại cực G, trở kháng tương đương là $R_1 = 20\text{ k}\Omega$:
>
> $$\frac{1}{2\pi f C_1} \le \frac{R_1}{10} = 2\text{ k}\Omega \Rightarrow C_1 \ge \frac{1}{2\pi (10^6)(2000)} \approx 80\text{ pF}$$
>
> - Tại cực S, trở kháng nhìn vào nguồn MOSFET là $1/g_m = 30\ \Omega$:
>
> $$\frac{1}{2\pi f C_S} \le \frac{1/g_m}{10} = 3\ \Omega \Rightarrow C_S \ge \frac{1}{2\pi (10^6)(3)} \approx 53\text{ nF}$$

### Tầng Common-Gate (CG), Source Follower (CD) & Ghép 2 tầng

#### Đề bài

**Bài 7.48 (Razavi, Fig. 7.75, tr. 365 & Fig. tr. 367 / PDF 366 & 368):** Tính độ lợi điện áp $A_v = v_{out}/v_{in}$ của mạch như hình vẽ. Giả sử $\lambda = 0$ và các tụ $C_1, C_B$ rất lớn (ngắn mạch trong chế độ AC).

<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 360 225" width="360" height="225">
  <g stroke="currentColor" fill="none" stroke-width="1.5" stroke-linecap="round" font-family="sans-serif" font-size="12">
    <text x="180" y="18" text-anchor="middle" fill="currentColor" stroke="none" font-weight="bold">Mạch CG có nhiều điện trở bias (Fig. 7.75)</text>
    <!-- VDD & RD -->
    <line x1="175" y1="34" x2="215" y2="34" stroke-width="2.2"/>
    <text x="222" y="38" fill="currentColor" stroke="none">VDD</text>
    <path d="M195,34 L195,44 L201,49 L189,55 L201,61 L189,67 L195,72 L195,120"/>
    <text x="182" y="58" text-anchor="end" fill="currentColor" stroke="none">RD</text>
    <!-- Vout -->
    <circle cx="195" cy="82" r="2.5" fill="currentColor"/>
    <line x1="195" y1="82" x2="255" y2="82"/>
    <circle cx="258" cy="82" r="3"/><text x="266" y="86" fill="currentColor" stroke="none">Vout</text>
    <!-- R3 & R4 -->
    <line x1="195" y1="82" x2="128" y2="82"/>
    <path d="M128,82 L128,90 L134,94 L122,100 L134,106 L122,112 L128,116 L128,125"/>
    <text x="116" y="106" text-anchor="end" fill="currentColor" stroke="none">R3</text>
    <circle cx="128" cy="125" r="2.5" fill="currentColor"/>
    <line x1="128" y1="125" x2="72" y2="125"/>
    <line x1="65" y1="115" x2="65" y2="135"/><line x1="72" y1="115" x2="72" y2="135"/>
    <line x1="48" y1="125" x2="65" y2="125"/>
    <line x1="48" y1="115" x2="48" y2="135"/><line x1="43" y1="119" x2="43" y2="131"/>
    <text x="68" y="110" text-anchor="middle" fill="currentColor" stroke="none">C1</text>
    <path d="M128,125 L128,136 L134,140 L122,146 L134,152 L122,158 L128,162 L128,175"/>
    <text x="116" y="152" text-anchor="end" fill="currentColor" stroke="none">R4</text>
    <!-- R2 từ D đến G -->
    <circle cx="195" cy="102" r="2.5" fill="currentColor"/>
    <line x1="195" y1="102" x2="210" y2="102"/>
    <path d="M210,102 L215,96 L221,108 L227,96 L233,108 L239,96 L244,102"/>
    <line x1="244" y1="102" x2="255" y2="102"/><line x1="255" y1="102" x2="255" y2="152"/>
    <text x="227" y="122" text-anchor="middle" fill="currentColor" stroke="none">R2</text>
    <!-- M1 (NMOS, gate bên phải) -->
    <line x1="216" y1="138" x2="216" y2="166" stroke-width="2.2"/>
    <line x1="195" y1="142" x2="216" y2="142"/><line x1="195" y1="162" x2="216" y2="162"/>
    <line x1="195" y1="120" x2="195" y2="142"/>
    <text x="180" y="156" text-anchor="end" fill="currentColor" stroke="none">M1</text>
    <!-- Input Vin ở S -->
    <line x1="195" y1="162" x2="195" y2="175"/>
    <line x1="92" y1="175" x2="195" y2="175"/>
    <circle cx="128" cy="175" r="2.5" fill="currentColor"/>
    <circle cx="89" cy="175" r="3"/><text x="80" y="179" text-anchor="end" fill="currentColor" stroke="none">Vin</text>
    <!-- R1 & CB ở G -->
    <line x1="216" y1="152" x2="295" y2="152"/>
    <circle cx="255" cy="152" r="2.5" fill="currentColor"/>
    <path d="M255,152 L255,168 L261,172 L249,178 L261,184 L249,190 L255,194 L255,204"/>
    <text x="242" y="183" text-anchor="end" fill="currentColor" stroke="none">R1</text>
    <line x1="295" y1="152" x2="295" y2="172"/>
    <line x1="284" y1="172" x2="306" y2="172"/><line x1="284" y1="179" x2="306" y2="179"/>
    <line x1="295" y1="179" x2="295" y2="204"/>
    <text x="311" y="180" fill="currentColor" stroke="none">CB</text>
    <line x1="244" y1="204" x2="266" y2="204"/><line x1="284" y1="204" x2="306" y2="204"/>
  </g>
</svg>

> **Question #1: Rút gọn AC và tính độ lợi điện áp Av**
>
> Khi ngắn mạch $C_1, C_B$ và $V_{DD}$ xuống đất AC, mạch trở thành tầng gì? Tính $A_v = v_{out}/v_{in}$.

> **Answer #1: Rút gọn AC và tính độ lợi điện áp Av**
>
> - Tụ $C_B$ nối tắt **cực G xuống mass AC** (nên $R_1$ bị ngắn mạch, còn $R_2$ mắc giữa $V_{out}$ và mass AC).
> - Tụ $C_1$ nối tắt nút giữa $R_3$ và $R_4$ xuống **mass AC** (nên $R_3$ mắc giữa $V_{out}$ và mass AC; $R_4$ mắc song song nguồn áp lý tưởng $V_{in}$ nên không ảnh hưởng $v_{out}/v_{in}$).
> - Tín hiệu $V_{in}$ vào **cực S**, lấy ra tại **cực D** $\Rightarrow$ tầng **Common-Gate (CG)** với tải tương đương $R_D \parallel R_2 \parallel R_3$.
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 340 120" width="340" height="120">
>   <g stroke="currentColor" fill="none" stroke-width="1.5" font-family="sans-serif" font-size="11">
>     <text x="170" y="16" text-anchor="middle" fill="currentColor" stroke="none" font-weight="bold">Mạch tương đương AC – Common-Gate rút gọn</text>
>     <circle cx="62" cy="86" r="2.8"/><text x="54" y="90" text-anchor="end" fill="currentColor" stroke="none">vin (S)</text>
>     <line x1="65" y1="86" x2="115" y2="86"/>
>     <text x="90" y="76" text-anchor="middle" fill="currentColor" stroke="none">G=0</text>
>     <!-- R4 song song vin -->
>     <line x1="90" y1="86" x2="90" y2="95"/><path d="M90,95 L95,99 L85,103 L95,107 L90,111"/>
>     <text x="100" y="106" fill="currentColor" stroke="none" font-size="10">R4 (GND)</text>
>     <!-- gm vgs -->
>     <line x1="175" y1="86" x2="175" y2="70"/>
>     <circle cx="175" cy="56" r="14"/>
>     <line x1="175" y1="48" x2="175" y2="62"/><polygon points="175,45 172,51 178,51" fill="currentColor"/>
>     <text x="180" y="102" fill="currentColor" stroke="none" font-size="10">i_d = gm·vin</text>
>     <line x1="175" y1="42" x2="295" y2="42"/>
>     <path d="M250,42 L250,52 L256,57 L244,64 L256,71 L244,78 L250,83 L250,104"/>
>     <text x="260" y="71" fill="currentColor" stroke="none">RD||R2||R3</text>
>     <line x1="238" y1="104" x2="262" y2="104"/>
>     <circle cx="298" cy="42" r="2.8"/><text x="305" y="46" fill="currentColor" stroke="none">vout</text>
>   </g>
> </svg>
>
> $$A_v = \frac{v_{out}}{v_{in}} = g_m (R_D \parallel R_2 \parallel R_3)$$

#### Đề bài

**Bài 7.49 (Razavi, Fig. 7.76, tr. 365 & Fig. tr. 367 / PDF 366 & 368):** Tầng Source Follower (CD) phân cực qua $R_G = 50\text{ k}\Omega$ nối lên $V_{DD} = 1.8\text{ V}$, có $R_S = 1\text{ k}\Omega$, $W/L = 20/0.18$ và $\lambda = 0.1\text{ V}^{-1}$. Tính độ lợi áp $A_v$.

<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 260 195" width="260" height="195">
  <g stroke="currentColor" fill="none" stroke-width="1.5" stroke-linecap="round" font-family="sans-serif" font-size="12">
    <text x="130" y="18" text-anchor="middle" fill="currentColor" stroke="none" font-weight="bold">Source Follower phân cực qua RG (Fig. 7.76)</text>
    <line x1="115" y1="36" x2="175" y2="36" stroke-width="2.2"/>
    <text x="182" y="40" fill="currentColor" stroke="none">VDD = 1.8V</text>
    <line x1="145" y1="36" x2="145" y2="82"/>
    <circle cx="145" cy="52" r="2.5" fill="currentColor"/>
    <line x1="145" y1="52" x2="122" y2="52"/>
    <path d="M122,52 L117,46 L110,58 L103,46 L96,58 L89,46 L84,52"/>
    <line x1="84" y1="52" x2="84" y2="92"/>
    <text x="103" y="42" text-anchor="middle" fill="currentColor" stroke="none">50 kΩ</text>
    <circle cx="84" cy="92" r="2.5" fill="currentColor"/>
    <line x1="55" y1="92" x2="124" y2="92"/>
    <circle cx="52" cy="92" r="3"/><text x="44" y="96" text-anchor="end" fill="currentColor" stroke="none">Vin</text>
    <line x1="124" y1="78" x2="124" y2="106" stroke-width="2.2"/>
    <line x1="124" y1="82" x2="145" y2="82"/><line x1="124" y1="102" x2="145" y2="102"/>
    <text x="155" y="96" fill="currentColor" stroke="none">M1</text>
    <line x1="145" y1="102" x2="145" y2="128"/>
    <circle cx="145" cy="115" r="2.5" fill="currentColor"/>
    <line x1="145" y1="115" x2="195" y2="115"/>
    <circle cx="198" cy="115" r="3"/><text x="206" y="119" fill="currentColor" stroke="none">Vout</text>
    <path d="M145,128 L151,133 L139,140 L151,147 L139,154 L151,161 L145,166"/>
    <line x1="145" y1="166" x2="145" y2="176"/>
    <text x="132" y="150" text-anchor="end" fill="currentColor" stroke="none">1 kΩ</text>
    <line x1="133" y1="176" x2="157" y2="176"/><line x1="137" y1="181" x2="153" y2="181"/>
  </g>
</svg>

> **Question #1: Tìm ID, gm, rO và độ lợi Av**
>
> Giải phương trình DC (vì $V_G = V_{DD} = 1.8\text{ V}$) rồi tính $A_v$ có kể đến $r_O$.

> **Answer #1: Tìm ID, gm, rO và độ lợi Av**
>
> Vì $I_G = 0$, $V_G = V_{DD} = 1.8\text{ V}$, nên $V_{GS} = V_{DS} = 1.8 - I_D R_S$. Với $k = \mu_n C_{ox}(W/L) = 22.22\text{ mA/V}^2$:
>
> $$I_D = \frac{1}{2} k (1.4 - 1000 I_D)^2 [1 + 0.1(1.8 - 1000 I_D)]$$
>
> Giải số/lặp được $I_D \approx 1.096\text{ mA}$, $V_{out} = I_D R_S \approx 1.096\text{ V}$, $V_{GS} - V_{TH} \approx 0.304\text{ V}$. Tham số nhỏ:
>
> $$g_m = \frac{2I_D}{V_{GS}-V_{TH}} \approx 7.22\text{ mS}, \quad r_O = \frac{1}{\lambda I_D} \approx 9.12\text{ k}\Omega$$
>
> $$R_S \parallel r_O = 1\text{ k}\Omega \parallel 9.12\text{ k}\Omega \approx 901\ \Omega$$
>
> $$A_v = \frac{R_S \parallel r_O}{\frac{1}{g_m} + (R_S \parallel r_O)} = \frac{901}{138.5 + 901} \approx 0.867$$

#### Đề bài

**Bài 7.56 (Razavi, Fig. 7.81, tr. 366 & Fig. tr. 368 / PDF 367 & 369):** Tầng Source Follower ($M_1, I_1$) nối tiếp với tầng Common-Gate ($M_2, R_D$) qua nút $X$. Giả sử $\lambda = 0$.
(a) Viết $v_{out}/v_{in} = (v_X/v_{in})(v_{out}/v_X)$ và tính độ lợi tổng.
(b) Rút gọn kết quả khi $g_{m1} = g_{m2}$.

<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 320 205" width="320" height="205">
  <g stroke="currentColor" fill="none" stroke-width="1.5" stroke-linecap="round" font-family="sans-serif" font-size="12">
    <text x="160" y="18" text-anchor="middle" fill="currentColor" stroke="none" font-weight="bold">Ghép Source Follower + Common-Gate (Fig. 7.81)</text>
    <line x1="85" y1="36" x2="235" y2="36" stroke-width="2.2"/>
    <text x="242" y="40" fill="currentColor" stroke="none">VDD</text>
    <!-- M1 -->
    <line x1="108" y1="36" x2="108" y2="96"/>
    <line x1="87" y1="92" x2="87" y2="120" stroke-width="2.2"/>
    <line x1="87" y1="96" x2="108" y2="96"/><line x1="87" y1="116" x2="108" y2="116"/>
    <line x1="56" y1="106" x2="87" y2="106"/>
    <circle cx="53" cy="106" r="3"/><text x="45" y="110" text-anchor="end" fill="currentColor" stroke="none">Vin</text>
    <text x="115" y="110" fill="currentColor" stroke="none">M1</text>
    <!-- RD -->
    <path d="M210,36 L210,48 L216,53 L204,60 L216,67 L204,74 L210,79 L210,96"/>
    <text x="222" y="66" fill="currentColor" stroke="none">RD</text>
    <circle cx="210" cy="82" r="2.5" fill="currentColor"/>
    <line x1="210" y1="82" x2="258" y2="82"/>
    <circle cx="261" cy="82" r="3"/><text x="269" y="86" fill="currentColor" stroke="none">Vout</text>
    <!-- M2 -->
    <line x1="231" y1="92" x2="231" y2="120" stroke-width="2.2"/>
    <line x1="210" y1="96" x2="231" y2="96"/><line x1="210" y1="116" x2="231" y2="116"/>
    <line x1="231" y1="106" x2="262" y2="106"/>
    <circle cx="265" cy="106" r="2.5" fill="currentColor"/><text x="272" y="110" fill="currentColor" stroke="none">Vb</text>
    <text x="200" y="110" text-anchor="end" fill="currentColor" stroke="none">M2</text>
    <!-- Nút X chung và I1 -->
    <line x1="108" y1="116" x2="108" y2="132"/>
    <line x1="210" y1="116" x2="210" y2="132"/>
    <line x1="108" y1="132" x2="210" y2="132"/>
    <circle cx="159" cy="132" r="2.5" fill="currentColor"/>
    <text x="159" y="124" text-anchor="middle" fill="currentColor" stroke="none" font-weight="bold">X</text>
    <line x1="159" y1="132" x2="159" y2="145"/>
    <circle cx="159" cy="158" r="13"/>
    <line x1="159" y1="149" x2="159" y2="164"/><polygon points="159,167 156,161 162,161" fill="currentColor"/>
    <text x="177" y="162" fill="currentColor" stroke="none">I1</text>
    <line x1="159" y1="171" x2="159" y2="184"/>
    <line x1="147" y1="184" x2="171" y2="184"/><line x1="151" y1="189" x2="167" y2="189"/>
  </g>
</svg>

> **Question #1: Tính độ lợi tổng (có kể đến hiệu ứng tải giữa 2 tầng)**
>
> Tìm $v_X/v_{in}$, $v_{out}/v_X$, tích $A_v$ và rút gọn khi $g_{m1} = g_{m2}$.

> **Answer #1: Tính độ lợi tổng (có kể đến hiệu ứng tải giữa 2 tầng)**
>
> Trở kháng nhìn vào cực nguồn của $M_2$ (tải của tầng Source Follower $M_1$) là $R_{in2} = 1/g_{m2}$:
>
> $$\frac{v_X}{v_{in}} = \frac{1/g_{m2}}{1/g_{m1} + 1/g_{m2}} = \frac{g_{m1}}{g_{m1} + g_{m2}}$$
>
> Độ lợi của tầng CG thứ hai (với $\lambda = 0$):
>
> $$\frac{v_{out}}{v_X} = g_{m2} R_D$$
>
> Nhân lại:
>
> $$A_v = \frac{v_{out}}{v_{in}} = \frac{g_{m1} g_{m2}}{g_{m1} + g_{m2}} R_D$$
>
> Khi $g_{m1} = g_{m2} = g_m$:
>
> $$A_v = \frac{1}{2} g_m R_D$$
>
> *(Liên hệ bài tập multistage Lecture 4_part1: tầng follower đóng vai trò đệm trở kháng giúp truyền tín hiệu sang tầng CG/CB trở kháng thấp!)*

#### Đề bài

**Bài 7.67 (Razavi, Fig. 7.89, tr. 370 / PDF 371):** Thiết kế tầng Common-Gate (CG) có nguồn dòng $I_1$ ở cực S để đạt trở kháng vào $R_{in} = 50\ \Omega$, độ lợi $A_v = 5$ và công suất tiêu thụ $P = 3\text{ mW}$ ($\lambda = 0$, $V_{DD} = 1.8\text{ V}$).

<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 250 195" width="250" height="195">
  <g stroke="currentColor" fill="none" stroke-width="1.5" stroke-linecap="round" font-family="sans-serif" font-size="12">
    <text x="125" y="18" text-anchor="middle" fill="currentColor" stroke="none" font-weight="bold">Thiết kế tầng CG (Fig. 7.89)</text>
    <line x1="100" y1="36" x2="150" y2="36" stroke-width="2.2"/>
    <text x="158" y="40" fill="currentColor" stroke="none">VDD = 1.8V</text>
    <path d="M125,36 L125,48 L131,53 L119,60 L131,67 L119,74 L125,79 L125,98"/>
    <text x="137" y="66" fill="currentColor" stroke="none">RD</text>
    <circle cx="125" cy="86" r="2.5" fill="currentColor"/>
    <line x1="125" y1="86" x2="178" y2="86"/>
    <circle cx="181" cy="86" r="3"/><text x="189" y="90" fill="currentColor" stroke="none">Vout</text>
    <line x1="104" y1="94" x2="104" y2="122" stroke-width="2.2"/>
    <line x1="104" y1="98" x2="125" y2="98"/><line x1="104" y1="118" x2="125" y2="118"/>
    <line x1="104" y1="108" x2="82" y2="108"/>
    <line x1="82" y1="108" x2="82" y2="122"/>
    <line x1="72" y1="122" x2="92" y2="122"/><line x1="75" y1="127" x2="89" y2="127"/>
    <text x="136" y="112" fill="currentColor" stroke="none">M1</text>
    <line x1="125" y1="118" x2="125" y2="138"/>
    <circle cx="125" cy="126" r="2.5" fill="currentColor"/>
    <line x1="68" y1="126" x2="125" y2="126"/>
    <circle cx="65" cy="126" r="3"/><text x="57" y="130" text-anchor="end" fill="currentColor" stroke="none">Vin</text>
    <circle cx="125" cy="152" r="13"/>
    <line x1="125" y1="143" x2="125" y2="158"/><polygon points="125,161 122,155 128,155" fill="currentColor"/>
    <text x="144" y="156" fill="currentColor" stroke="none">I1</text>
    <line x1="125" y1="165" x2="125" y2="178"/>
    <line x1="113" y1="178" x2="137" y2="178"/>
  </g>
</svg>

> **Question #1: Tính I1, gm, RD và W/L**
>
> Thiết kế tất cả thông số cho tầng CG thỏa mãn $R_{in} = 50\ \Omega$, $A_v = 5$, $P = 3\text{ mW}$.

> **Answer #1: Tính I1, gm, RD và W/L**
>
> - Dòng phân cực: $I_1 = \frac{P}{V_{DD}} = \frac{3\text{ mW}}{1.8\text{ V}} \approx 1.667\text{ mA}$.
> - Trở kháng vào tầng CG: $R_{in} = \frac{1}{g_m} = 50\ \Omega \Rightarrow g_m = 20\text{ mS}$.
> - Độ lợi: $A_v = g_m R_D = 5 \Rightarrow R_D = 5 \times 50 = 250\ \Omega$.
> - Kích thước transistor:
>
> $$\frac{W}{L} = \frac{g_m^2}{2\mu_n C_{ox} I_1} = \frac{(0.02)^2}{2\times 200\times 10^{-6}\times 1.667\times 10^{-3}} = 600$$
>
> Kiểm tra điểm tĩnh: $V_{ov} = \frac{2I_1}{g_m} \approx 0.167\text{ V}$, $V_{out} = 1.8 - 1.667\times 10^{-3}\times 250 \approx 1.383\text{ V}$ (bão hòa thoải mái với $V_G = 0\text{ V}$, $V_S = -0.567\text{ V}$).

#### Đề bài

**Bài 7.71 (Razavi, Fig. 7.93, tr. 371–372 / PDF 372–373):** Thiết kế mạch Source Follower (phân cực qua $R_G$ nối lên $V_{DD} = 1.8\text{ V}$) đạt độ lợi $A_v = 0.8$, công suất $P = 2\text{ mW}$, điện áp DC ngõ ra $V_{out,DC} = V_{DD}/2 = 0.9\text{ V}$ và $Z_{in} > 10\text{ k}\Omega$ ($\lambda = 0$).

> **Question #1: Thiết kế RG, RS và W/L**
>
> Tìm các thông số linh kiện của mạch Source Follower.

> **Answer #1: Thiết kế RG, RS và W/L**
>
> - Chọn $R_G > 10\text{ k}\Omega$ (ví dụ $R_G = 20\text{ k}\Omega$ hoặc $50\text{ k}\Omega$ để đảm bảo $Z_{in} > 10\text{ k}\Omega$).
> - Dòng tĩnh: $I_D = \frac{P}{V_{DD}} = \frac{2\text{ mW}}{1.8\text{ V}} \approx 1.111\text{ mA}$.
> - Điện trở cực nguồn: $R_S = \frac{V_{out,DC}}{I_D} = \frac{0.9}{1.111\times 10^{-3}} = 810\ \Omega$.
> - Từ độ lợi:
>
> $$A_v = \frac{R_S}{1/g_m + R_S} = 0.8 \Rightarrow \frac{1}{g_m} = \frac{R_S}{4} = 202.5\ \Omega \Rightarrow g_m \approx 4.94\text{ mS}$$
>
> - Tỷ lệ $W/L$:
>
> $$\frac{W}{L} = \frac{g_m^2}{2\mu_n C_{ox} I_D} = \frac{(4.938\times 10^{-3})^2}{2\times 200\times 10^{-6}\times 1.111\times 10^{-3}} \approx 54.87$$
>
> Kiểm tra: $V_{ov} = \frac{2I_D}{g_m} = 0.45\text{ V}$, $V_{GS} = 0.85\text{ V}$ (cùng $V_{out,DC} = 0.9\text{ V}$ $\Rightarrow V_{G,DC} = 1.75\text{ V} \approx V_{DD}$).
