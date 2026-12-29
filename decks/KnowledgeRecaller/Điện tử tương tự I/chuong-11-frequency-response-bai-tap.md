# Điện tử tương tự I

## Chương 11: Đáp ứng tần số (Frequency Response)

*Nguồn bài tập: Fundamentals of Microelectronics – Behzad Razavi, Chapter 11 (tr. 589–599 / PDF 590–600).*

### Biểu đồ Bode và ghép tầng khuếch đại

#### Đề bài

**Bài 11.6 (Razavi, tr. 589 / PDF 590):** Một mạch khuếch đại có hai điểm cực (pole) tại $f_{p1} = 100\text{ MHz}$ và $f_{p2} = 10\text{ GHz}$, và một điểm không (zero) tại $f_z = 1\text{ GHz}$. Vẽ biểu đồ Bode biên độ $|V_{out}/V_{in}|$ (theo dB).

> **Question #1: Xác định độ dốc từng đoạn và vẽ biểu đồ Bode**
>
> Nêu độ dốc (dB/decade) ở mỗi khoảng tần số và phác họa biểu đồ Bode biên độ.

> **Answer #1: Xác định độ dốc từng đoạn và vẽ biểu đồ Bode**
>
> Theo quy tắc Bode: mỗi **cực** làm độ dốc giảm $-20\text{ dB/dec}$, mỗi **zero** làm độ dốc tăng $+20\text{ dB/dec}$.
>
> | Khoảng tần số | Thành phần tác động | Độ dốc (dB/dec) |
> |---|---|---|
> | $f < 100\text{ MHz}$ | Chưa gặp cực/zero | $0$ |
> | $100\text{ MHz} < f < 1\text{ GHz}$ | Qua $f_{p1}$ | $-20$ |
> | $1\text{ GHz} < f < 10\text{ GHz}$ | Qua $f_z$ ($-20 + 20$) | $0$ |
> | $f > 10\text{ GHz}$ | Qua $f_{p2}$ | $-20$ |
>
> Tại $f = 1\text{ GHz}$ (cao hơn $f_{p1}$ đúng 1 decade), biên độ đã giảm đúng $20\text{ dB}$ so với mức trung tần $A_0$ (dB) và giữ phẳng tới $10\text{ GHz}$ rồi tiếp tục giảm $-20\text{ dB/dec}$.
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 430 185" width="430" height="185">
>   <g stroke="currentColor" fill="none" stroke-width="1.5" font-family="sans-serif" font-size="11">
>     <text x="215" y="18" text-anchor="middle" fill="currentColor" stroke="none" font-size="12" font-weight="bold">Biểu đồ Bode biên độ – Bài 11.6</text>
>     <!-- Trục -->
>     <line x1="60" y1="150" x2="395" y2="150"/>
>     <line x1="60" y1="155" x2="60" y2="30"/>
>     <text x="54" y="45" text-anchor="end" fill="currentColor" stroke="none">A0</text>
>     <text x="54" y="95" text-anchor="end" fill="currentColor" stroke="none">A0−20dB</text>
>     <!-- Mốc tần số -->
>     <line x1="140" y1="147" x2="140" y2="153"/><text x="140" y="168" text-anchor="middle" fill="currentColor" stroke="none">100 MHz</text>
>     <line x1="230" y1="147" x2="230" y2="153"/><text x="230" y="168" text-anchor="middle" fill="currentColor" stroke="none">1 GHz</text>
>     <line x1="320" y1="147" x2="320" y2="153"/><text x="320" y="168" text-anchor="middle" fill="currentColor" stroke="none">10 GHz</text>
>     <!-- Đường gióng -->
>     <line x1="140" y1="42" x2="140" y2="150" stroke-dasharray="3,3" stroke-opacity="0.4"/>
>     <line x1="230" y1="92" x2="230" y2="150" stroke-dasharray="3,3" stroke-opacity="0.4"/>
>     <line x1="320" y1="92" x2="320" y2="150" stroke-dasharray="3,3" stroke-opacity="0.4"/>
>     <line x1="60" y1="92" x2="230" y2="92" stroke-dasharray="3,3" stroke-opacity="0.4"/>
>     <!-- Đường Bode -->
>     <path d="M60,42 L140,42 L230,92 L320,92 L390,131" stroke-width="2.4"/>
>     <text x="100" y="36" text-anchor="middle" fill="currentColor" stroke="none" font-size="10">0 dB/dec</text>
>     <text x="195" y="61" text-anchor="middle" fill="currentColor" stroke="none" font-size="10">−20 dB/dec</text>
>     <text x="275" y="85" text-anchor="middle" fill="currentColor" stroke="none" font-size="10">0 dB/dec</text>
>     <text x="366" y="106" text-anchor="middle" fill="currentColor" stroke="none" font-size="10">−20 dB/dec</text>
>   </g>
> </svg>

#### Đề bài

**Bài 11.9 & 11.10 (Razavi, Fig. 11.63, tr. 590 / PDF 591):** Hai tầng khuếch đại CS giống hệt nhau mắc nối tiếp có tải $C_L$ ở mỗi ngõ ra ($X$ và $V_{out}$). Bỏ qua hiệu ứng điều biến chiều dài kênh ($\lambda = 0$) và mọi tụ ký sinh khác.
- **Bài 11.9:** Vẽ biểu đồ Bode của $|V_{out}/V_{in}|$.
- **Bài 11.10:** Tìm hàm truyền, biểu thức $|V_{out}/V_{in}(j\omega)|$ và băng thông $-3\text{ dB}$ của mạch.

<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 380 185" width="380" height="185">
  <g stroke="currentColor" fill="none" stroke-width="1.5" stroke-linecap="round" font-family="sans-serif" font-size="12">
    <text x="190" y="18" text-anchor="middle" fill="currentColor" stroke="none" font-weight="bold">Hai tầng CS giống nhau ghép nối tiếp (Fig. 11.63)</text>
    <line x1="90" y1="34" x2="290" y2="34" stroke-width="2.2"/>
    <text x="298" y="38" fill="currentColor" stroke="none">VDD</text>
    <!-- Tầng 1 -->
    <path d="M120,34 L120,46 L126,51 L114,58 L126,65 L114,72 L120,77 L120,104"/>
    <text x="108" y="64" text-anchor="end" fill="currentColor" stroke="none">RD</text>
    <line x1="99" y1="100" x2="99" y2="128" stroke-width="2.2"/>
    <line x1="99" y1="104" x2="120" y2="104"/><line x1="99" y1="124" x2="120" y2="124"/>
    <line x1="64" y1="114" x2="99" y2="114"/>
    <circle cx="61" cy="114" r="3"/><text x="53" y="118" text-anchor="end" fill="currentColor" stroke="none">Vin</text>
    <text x="128" y="119" fill="currentColor" stroke="none">M1</text>
    <line x1="120" y1="124" x2="120" y2="162"/>
    <line x1="108" y1="162" x2="132" y2="162"/>
    <!-- Nút X + CL -->
    <circle cx="120" cy="88" r="2.5" fill="currentColor"/>
    <line x1="120" y1="88" x2="200" y2="88"/>
    <text x="175" y="80" text-anchor="middle" fill="currentColor" stroke="none">X</text>
    <circle cx="170" cy="88" r="2.5" fill="currentColor"/>
    <line x1="170" y1="88" x2="170" y2="124"/>
    <line x1="160" y1="124" x2="180" y2="124"/><line x1="160" y1="131" x2="180" y2="131"/>
    <line x1="170" y1="131" x2="170" y2="162"/>
    <line x1="158" y1="162" x2="182" y2="162"/>
    <text x="184" y="132" fill="currentColor" stroke="none">CL</text>
    <line x1="200" y1="88" x2="200" y2="114"/><line x1="200" y1="114" x2="244" y2="114"/>
    <!-- Tầng 2 -->
    <path d="M265,34 L265,46 L271,51 L259,58 L271,65 L259,72 L265,77 L265,104"/>
    <text x="253" y="64" text-anchor="end" fill="currentColor" stroke="none">RD</text>
    <line x1="244" y1="100" x2="244" y2="128" stroke-width="2.2"/>
    <line x1="244" y1="104" x2="265" y2="104"/><line x1="244" y1="124" x2="265" y2="124"/>
    <text x="273" y="119" fill="currentColor" stroke="none">M2</text>
    <line x1="265" y1="124" x2="265" y2="162"/>
    <line x1="253" y1="162" x2="277" y2="162"/>
    <!-- Vout + CL -->
    <circle cx="265" cy="88" r="2.5" fill="currentColor"/>
    <line x1="265" y1="88" x2="340" y2="88"/>
    <circle cx="343" cy="88" r="3"/><text x="351" y="92" fill="currentColor" stroke="none">Vout</text>
    <circle cx="312" cy="88" r="2.5" fill="currentColor"/>
    <line x1="312" y1="88" x2="312" y2="124"/>
    <line x1="302" y1="124" x2="322" y2="124"/><line x1="302" y1="131" x2="322" y2="131"/>
    <line x1="312" y1="131" x2="312" y2="162"/>
    <line x1="300" y1="162" x2="324" y2="162"/>
    <text x="326" y="132" fill="currentColor" stroke="none">CL</text>
  </g>
</svg>

> **Question #1: Bài 11.9 – Hàm truyền và biểu đồ Bode**
>
> Tìm cực trùng $\omega_p$ và vẽ độ dốc biểu đồ Bode.

> **Answer #1: Bài 11.9 – Hàm truyền và biểu đồ Bode**
>
> Mỗi tầng có hàm truyền $\frac{-g_m R_D}{1 + s R_D C_L}$, nên:
>
> $$\frac{V_{out}}{V_{in}}(s) = \frac{(g_m R_D)^2}{\left(1 + \frac{s}{\omega_p}\right)^2}, \quad \omega_p = \frac{1}{R_D C_L}$$
>
> Vì có **2 cực trùng nhau** tại $\omega_p$, biểu đồ Bode giữ phẳng ở $20\log(g_m R_D)^2$ với $\omega < \omega_p$ rồi giảm mạnh với độ dốc **$-40\text{ dB/dec}$** khi $\omega > \omega_p$.
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 360 135" width="360" height="135">
>   <g stroke="currentColor" fill="none" stroke-width="1.5" font-family="sans-serif" font-size="11">
>     <line x1="55" y1="108" x2="335" y2="108"/><line x1="55" y1="114" x2="55" y2="20"/>
>     <text x="48" y="34" text-anchor="end" fill="currentColor" stroke="none">(gmRD)²</text>
>     <line x1="175" y1="30" x2="175" y2="108" stroke-dasharray="3,3" stroke-opacity="0.45"/>
>     <text x="175" y="124" text-anchor="middle" fill="currentColor" stroke="none">ωp = 1/(RD·CL)</text>
>     <path d="M55,30 L175,30 L285,104" stroke-width="2.3"/>
>     <text x="115" y="24" text-anchor="middle" fill="currentColor" stroke="none" font-size="10">0 dB/dec</text>
>     <text x="255" y="64" fill="currentColor" stroke="none" font-size="10">−40 dB/dec</text>
>   </g>
> </svg>

> **Question #2: Bài 11.10 – Băng thông −3 dB của hai tầng ghép**
>
> Chứng minh băng thông $-3\text{ dB}$ của mạch 2 tầng nhỏ hơn cực $\omega_p$ của mỗi tầng theo hệ số $\sqrt{\sqrt{2}-1} \approx 0.644$.

> **Answer #2: Bài 11.10 – Băng thông −3 dB của hai tầng ghép**
>
> Thay $s = j\omega$:
>
> $$\left|\frac{V_{out}}{V_{in}}(j\omega)\right| = \frac{(g_m R_D)^2}{1 + (\omega/\omega_p)^2}$$
>
> Tại băng thông $-3\text{ dB}$, biên độ giảm $\sqrt{2}$ lần so với DC:
>
> $$1 + \left(\frac{\omega_{-3\text{dB}}}{\omega_p}\right)^2 = \sqrt{2} \Rightarrow \omega_{-3\text{dB}} = \omega_p \sqrt{\sqrt{2} - 1} \approx 0.644\,\omega_p$$
>
> *Ý nghĩa:* Ghép nhiều tầng khuếch đại giống nhau luôn làm thu hẹp băng thông.

### Định lý Miller và tụ ký sinh MOSFET

#### Đề bài

**Bài 11.16 (Razavi, Fig. 11.68, tr. 591–592 / PDF 592–593):** Áp dụng định lý Miller cho điện trở hồi tiếp $R_F$ ở mạch CE như hình vẽ để ước lượng độ lợi điện áp $V_{out}/V_{in}$. Giả sử $V_A = \infty$ và $R_F$ đủ lớn để xấp xỉ $v_{out}/v_X \approx -g_m R_C$.

<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 320 190" width="320" height="190">
  <g stroke="currentColor" fill="none" stroke-width="1.5" stroke-linecap="round" font-family="sans-serif" font-size="12">
    <text x="160" y="18" text-anchor="middle" fill="currentColor" stroke="none" font-weight="bold">Mạch CE có điện trở hồi tiếp RF (Fig. 11.68)</text>
    <line x1="155" y1="34" x2="210" y2="34" stroke-width="2.2"/>
    <text x="218" y="38" fill="currentColor" stroke="none">VCC</text>
    <path d="M182,34 L182,46 L188,51 L176,58 L188,65 L176,72 L182,77 L182,112"/>
    <text x="194" y="64" fill="currentColor" stroke="none">RC</text>
    <circle cx="182" cy="96" r="2.5" fill="currentColor"/>
    <line x1="182" y1="96" x2="242" y2="96"/>
    <circle cx="245" cy="96" r="3"/><text x="253" y="100" fill="currentColor" stroke="none">Vout</text>
    <!-- RF giữa X và Vout -->
    <line x1="182" y1="96" x2="152" y2="96"/>
    <path d="M152,96 L147,90 L140,102 L133,90 L126,102 L119,90 L114,96"/>
    <line x1="114" y1="96" x2="108" y2="96"/><line x1="108" y1="96" x2="108" y2="128"/>
    <text x="133" y="83" text-anchor="middle" fill="currentColor" stroke="none">RF</text>
    <!-- BJT Q1 -->
    <line x1="158" y1="109" x2="158" y2="147" stroke-width="2.2"/>
    <line x1="158" y1="119" x2="182" y2="112"/>
    <line x1="158" y1="137" x2="182" y2="144"/>
    <polygon points="182,144 173,138 175,146" fill="currentColor"/>
    <text x="192" y="132" fill="currentColor" stroke="none">Q1</text>
    <line x1="182" y1="144" x2="182" y2="168"/>
    <line x1="170" y1="168" x2="194" y2="168"/>
    <!-- RB + Vin -->
    <circle cx="108" cy="128" r="2.5" fill="currentColor"/>
    <text x="115" y="142" fill="currentColor" stroke="none">X</text>
    <line x1="108" y1="128" x2="158" y2="128"/>
    <path d="M108,128 L103,122 L96,134 L89,122 L82,134 L75,122 L70,128"/>
    <line x1="50" y1="128" x2="70" y2="128"/>
    <circle cx="47" cy="128" r="3"/><text x="40" y="132" text-anchor="end" fill="currentColor" stroke="none">Vin</text>
    <text x="89" y="116" text-anchor="middle" fill="currentColor" stroke="none">RB</text>
  </g>
</svg>

> **Question #1: Tách RF theo định lý Miller và ước lượng Av**
>
> Vẽ mạch tương đương sau khi tách $R_F$ về nút $X$ và $V_{out}$, rồi tính $V_{out}/V_{in}$.

> **Answer #1: Tách RF theo định lý Miller và ước lượng Av**
>
> Với độ lợi giữa nút $X$ và $V_{out}$ xấp xỉ $A_v \approx -g_m R_C$, định lý Miller tách $R_F$ thành hai điện trở nối mass:
>
> $$R_{M1} = \frac{R_F}{1 - A_v} \approx \frac{R_F}{1 + g_m R_C}, \quad R_{M2} = \frac{R_F}{1 - 1/A_v} \approx R_F \cdot \frac{g_m R_C}{1 + g_m R_C} \approx R_F$$
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 420 130" width="420" height="130">
>   <g stroke="currentColor" fill="none" stroke-width="1.5" font-family="sans-serif" font-size="11">
>     <text x="210" y="16" text-anchor="middle" fill="currentColor" stroke="none" font-weight="bold">Mạch tương đương sau khi tách Miller điện trở RF</text>
>     <circle cx="45" cy="48" r="2.8"/><text x="38" y="52" text-anchor="end" fill="currentColor" stroke="none">vin</text>
>     <path d="M48,48 L58,48 L63,42 L70,54 L77,42 L84,54 L89,48 L155,48"/>
>     <text x="73" y="36" text-anchor="middle" fill="currentColor" stroke="none">RB</text>
>     <text x="115" y="40" text-anchor="middle" fill="currentColor" stroke="none">X</text>
>     <!-- r_pi -->
>     <circle cx="115" cy="48" r="2.5" fill="currentColor"/>
>     <path d="M115,48 L115,60 L121,65 L109,72 L121,79 L109,86 L115,91 L115,108"/>
>     <text x="103" y="79" text-anchor="end" fill="currentColor" stroke="none">rπ</text>
>     <!-- RM1 -->
>     <circle cx="155" cy="48" r="2.5" fill="currentColor"/>
>     <path d="M155,48 L155,60 L161,65 L149,72 L161,79 L149,86 L155,91 L155,108"/>
>     <text x="165" y="79" fill="currentColor" stroke="none">RM1</text>
>     <!-- gm vpi -->
>     <line x1="255" y1="48" x2="365" y2="48"/>
>     <circle cx="255" cy="78" r="14"/>
>     <line x1="255" y1="48" x2="255" y2="64"/><line x1="255" y1="92" x2="255" y2="108"/>
>     <line x1="255" y1="70" x2="255" y2="84"/><polygon points="255,87 252,81 258,81" fill="currentColor"/>
>     <text x="274" y="81" fill="currentColor" stroke="none">gm·vπ</text>
>     <!-- RC || RM2 -->
>     <path d="M325,48 L325,60 L331,65 L319,72 L331,79 L319,86 L325,91 L325,108"/>
>     <text x="334" y="79" fill="currentColor" stroke="none">RC||RM2</text>
>     <circle cx="368" cy="48" r="2.8"/><text x="376" y="52" fill="currentColor" stroke="none">vout</text>
>     <line x1="115" y1="108" x2="325" y2="108"/>
>     <line x1="220" y1="108" x2="220" y2="118"/><line x1="208" y1="118" x2="232" y2="118"/>
>   </g>
> </svg>
>
> Gọi $R_p = r_\pi \parallel R_{M1} = r_\pi \parallel \frac{R_F}{1 + g_m R_C}$, ta có:
>
> $$\frac{v_{out}}{v_{in}} = \frac{v_X}{v_{in}} \cdot \frac{v_{out}}{v_X} \approx \frac{R_p}{R_B + R_p} \cdot \left[-g_m (R_C \parallel R_{M2})\right]$$

#### Đề bài

**Bài 11.19 & 11.20 (Razavi, Fig. 11.71 & 11.72, tr. 591–593 / PDF 592–594):** Dùng định lý Miller ước lượng điện dung ngõ vào $C_{in}$ của:
- **Bài 11.19 (Fig. 11.71):** Tầng CS tải nguồn dòng lý tưởng, có tụ $C_F$ giữa G và D ($\lambda > 0$). Hỏi chuyện gì xảy ra khi $\lambda \to 0$?
- **Bài 11.20 (Fig. 11.72):** Tầng Source Follower tải nguồn dòng lý tưởng, có tụ $C_F$ giữa G và S ($\lambda > 0$).

<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 420 175" width="420" height="175">
  <g stroke="currentColor" fill="none" stroke-width="1.5" stroke-linecap="round" font-family="sans-serif" font-size="12">
    <!-- 11.19 CS -->
    <text x="105" y="18" text-anchor="middle" fill="currentColor" stroke="none" font-weight="bold">Fig. 11.71 (CS)</text>
    <line x1="95" y1="34" x2="145" y2="34" stroke-width="2.2"/><text x="152" y="38" fill="currentColor" stroke="none">VDD</text>
    <line x1="120" y1="34" x2="120" y2="48"/>
    <circle cx="120" cy="60" r="12"/><line x1="120" y1="52" x2="120" y2="66"/><polygon points="120,69 117,63 123,63" fill="currentColor"/>
    <line x1="120" y1="72" x2="120" y2="108"/>
    <circle cx="120" cy="88" r="2.5" fill="currentColor"/>
    <line x1="80" y1="88" x2="120" y2="88"/>
    <line x1="73" y1="78" x2="73" y2="98"/><line x1="80" y1="78" x2="80" y2="98"/>
    <text x="76" y="72" text-anchor="middle" fill="currentColor" stroke="none">CF</text>
    <line x1="60" y1="88" x2="73" y2="88"/><line x1="60" y1="88" x2="60" y2="118"/>
    <circle cx="60" cy="118" r="2.5" fill="currentColor"/>
    <line x1="40" y1="118" x2="99" y2="118"/><circle cx="37" cy="118" r="2.8"/><text x="34" y="138" fill="currentColor" stroke="none">Cin</text>
    <line x1="99" y1="104" x2="99" y2="132" stroke-width="2.2"/>
    <line x1="99" y1="108" x2="120" y2="108"/><line x1="99" y1="128" x2="120" y2="128"/>
    <line x1="120" y1="128" x2="120" y2="152"/><line x1="108" y1="152" x2="132" y2="152"/>
    <!-- 11.20 SF -->
    <text x="315" y="18" text-anchor="middle" fill="currentColor" stroke="none" font-weight="bold">Fig. 11.72 (Source Follower)</text>
    <line x1="305" y1="34" x2="355" y2="34" stroke-width="2.2"/><text x="362" y="38" fill="currentColor" stroke="none">VDD</text>
    <line x1="330" y1="34" x2="330" y2="54"/>
    <line x1="309" y1="50" x2="309" y2="78" stroke-width="2.2"/>
    <line x1="309" y1="54" x2="330" y2="54"/><line x1="309" y1="74" x2="330" y2="74"/>
    <line x1="255" y1="64" x2="309" y2="64"/>
    <circle cx="252" cy="64" r="2.8"/><text x="244" y="68" text-anchor="end" fill="currentColor" stroke="none">Cin</text>
    <circle cx="272" cy="64" r="2.5" fill="currentColor"/>
    <line x1="272" y1="64" x2="272" y2="96"/><line x1="272" y1="96" x2="292" y2="96"/>
    <line x1="292" y1="86" x2="292" y2="106"/><line x1="299" y1="86" x2="299" y2="106"/>
    <text x="295" y="122" text-anchor="middle" fill="currentColor" stroke="none">CF</text>
    <line x1="299" y1="96" x2="330" y2="96"/>
    <circle cx="330" cy="96" r="2.5" fill="currentColor"/>
    <line x1="330" y1="74" x2="330" y2="112"/>
    <circle cx="330" cy="124" r="12"/><line x1="330" y1="116" x2="330" y2="130"/><polygon points="330,133 327,127 333,127" fill="currentColor"/>
    <line x1="330" y1="136" x2="330" y2="152"/><line x1="318" y1="152" x2="342" y2="152"/>
  </g>
</svg>

> **Question #1: Điện dung vào Cin của tầng CS (11.19) và SF (11.20)**
>
> So sánh hiện tượng **nhân Miller** ở tầng đảo pha CS với hiện tượng **bootstrapping** ở tầng lặp điện áp SF.

> **Answer #1: Điện dung vào Cin của tầng CS (11.19) và SF (11.20)**
>
> - **Bài 11.19 (CS):** Độ lợi tần thấp $A_v = -g_m r_O$, nên:
>
> $$C_{in} = (1 - A_v) C_F = (1 + g_m r_O) C_F$$
>
> Khi $\lambda \to 0$, $r_O = 1/(\lambda I_D) \to \infty$ $\Rightarrow$ $C_{in} \to \infty$ (hiệu ứng nhân Miller cực đại!).
>
> - **Bài 11.20 (Source Follower):** Độ lợi tần thấp $A_v = \frac{g_m r_O}{1 + g_m r_O}$, nên:
>
> $$C_{in} = (1 - A_v) C_F = \frac{C_F}{1 + g_m r_O} \ll C_F$$
>
> Ngõ ra bám theo ngõ vào ($A_v \approx 1$) làm điện áp hai đầu $C_F$ rất nhỏ $\Rightarrow$ giảm mạnh điện dung ngõ vào (**bootstrapping**).

#### Đề bài

**Bài 11.22 (Razavi, Fig. 11.74, tr. 592–593 / PDF 593–594):** Dùng định lý Miller ước lượng cực ngõ vào và cực ngõ ra của mạch CE có tụ $C_F$ giữa B và C ($V_A = \infty$, bỏ qua các tụ khác).

<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 300 175" width="300" height="175">
  <g stroke="currentColor" fill="none" stroke-width="1.5" stroke-linecap="round" font-family="sans-serif" font-size="12">
    <text x="150" y="18" text-anchor="middle" fill="currentColor" stroke="none" font-weight="bold">CE có tụ hồi tiếp CF (Fig. 11.74)</text>
    <line x1="150" y1="34" x2="205" y2="34" stroke-width="2.2"/><text x="212" y="38" fill="currentColor" stroke="none">VCC</text>
    <path d="M175,34 L175,46 L181,51 L169,58 L181,65 L169,72 L175,77 L175,108"/>
    <text x="187" y="64" fill="currentColor" stroke="none">RC</text>
    <circle cx="175" cy="92" r="2.5" fill="currentColor"/>
    <line x1="175" y1="92" x2="232" y2="92"/><circle cx="235" cy="92" r="3"/><text x="243" y="96" fill="currentColor" stroke="none">Vout</text>
    <!-- CF -->
    <line x1="175" y1="92" x2="140" y2="92"/>
    <line x1="133" y1="82" x2="133" y2="102"/><line x1="140" y1="82" x2="140" y2="102"/>
    <text x="136" y="75" text-anchor="middle" fill="currentColor" stroke="none">CF</text>
    <line x1="133" y1="92" x2="112" y2="92"/><line x1="112" y1="92" x2="112" y2="124"/>
    <circle cx="112" cy="124" r="2.5" fill="currentColor"/>
    <!-- RB + Vin -->
    <path d="M112,124 L106,118 L99,130 L92,118 L85,130 L78,118 L73,124"/>
    <line x1="50" y1="124" x2="73" y2="124"/><circle cx="47" cy="124" r="3"/><text x="39" y="128" text-anchor="end" fill="currentColor" stroke="none">Vin</text>
    <text x="92" y="112" text-anchor="middle" fill="currentColor" stroke="none">RB</text>
    <line x1="112" y1="124" x2="152" y2="124"/>
    <line x1="152" y1="106" x2="152" y2="142" stroke-width="2.2"/>
    <line x1="152" y1="115" x2="175" y2="108"/><line x1="152" y1="133" x2="175" y2="140"/>
    <polygon points="175,140 166,134 168,142" fill="currentColor"/>
    <line x1="175" y1="140" x2="175" y2="160"/><line x1="163" y1="160" x2="187" y2="160"/>
  </g>
</svg>

> **Question #1: Tính cực ngõ vào ωp,in và cực ngõ ra ωp,out**
>
> Chú ý đừng quên $r_\pi$ ở cực B!

> **Answer #1: Tính cực ngõ vào ωp,in và cực ngõ ra ωp,out**
>
> Độ lợi áp từ cực B đến cực C là $A_v = -g_m R_C$. Tách Miller $C_F$ về hai phía:
>
> $$C_{in} = (1 + g_m R_C) C_F, \quad C_{out} = \left(1 + \frac{1}{g_m R_C}\right) C_F$$
>
> Trở kháng Thévenin tại cực B là $R_{B} \parallel r_\pi$, tại cực C là $R_C$:
>
> $$\omega_{p,in} = \frac{1}{(R_B \parallel r_\pi)(1 + g_m R_C) C_F}, \quad \omega_{p,out} = \frac{1}{R_C\left(1 + \frac{1}{g_m R_C}\right) C_F}$$

#### Đề bài

**Bài 11.25 (Razavi, Fig. 11.77, tr. 592 & Fig. tr. 594 / PDF 593 & 595):** Với 3 mạch CMOS (a) CS tải nguồn dòng PMOS, (b) PMOS CS tải nguồn dòng NMOS, (c) CS có $R_S$ tải PMOS $M_2$ ($R_E$ ở S của $M_2$), hãy xác định **mọi tụ ký sinh** của từng MOSFET ($C_{GS}, C_{GD}, C_{DB}, C_{SB}$), tụ nào **mắc song song** và tụ nào **bị nối đất cả 2 đầu** (không tác dụng).

> **Question #1: Phân loại tụ ký sinh trong Fig. 11.77(a), (b), (c)**
>
> Chỉ ra tụ nối đất cả 2 đầu, tụ song song về mass và tụ bắc cầu (gây Miller) ở từng mạch.

> **Answer #1: Phân loại tụ ký sinh trong Fig. 11.77(a), (b), (c)**
>
> - **Mạch (a) ($M_1$ NMOS CS, $M_2$ PMOS tải bias $V_b$):**
>   - Nối đất AC cả 2 đầu: $C_{SB1}$ và $C_{SB2}$.
>   - Tại ngõ vào: $C_{GS1}$ nối đất; bắc cầu (Miller): $C_{GD1}$.
>   - Tại ngõ ra ($V_{out}$): **$C_{DB1} \parallel C_{DB2} \parallel C_{GD2}$** (đều nối từ $V_{out}$ về đất AC).
> - **Mạch (b) ($M_2$ PMOS CS, $M_1$ NMOS tải bias $V_b$):**
>   - Nối đất AC cả 2 đầu: $C_{SB1}$ và $C_{SB2}$.
>   - Tại ngõ vào: $C_{GS2}$ nối đất; bắc cầu (Miller): $C_{GD2}$.
>   - Tại ngõ ra: **$C_{DB1} \parallel C_{DB2} \parallel C_{GD1}$**.
> - **Mạch (c) ($M_2$ PMOS có $R_E$ ở S, $M_1$ NMOS có $R_S$ ở S):**
>   - Không tụ $C_{SB}$ nào bị nối tắt! $C_{SB2}$ song song $R_E$ về đất AC; $C_{SB1}$ song song $R_S$ về đất AC.
>   - Tại $V_{out}$: $C_{DB1} \parallel C_{DB2}$.
>   - Bắc cầu: $C_{GD2}$ (giữa $V_{in}$ và $V_{out}$), $C_{GD1}$ (giữa $V_{out}$ và AC GND vì G của $M_1$ nối $V_{b1}$), $C_{GS2}$ (giữa $V_{in}$ và cực S của $M_2$), $C_{GS1}$ (giữa cực S của $M_1$ và AC GND).

### Cực CE/CS theo mô hình cao tần và so sánh với nghiệm chính xác

#### Đề bài

**Bài 11.35 (Razavi, Fig. 11.29a, tr. 559 & 595 / PDF 560 & 596):** Áp dụng định lý Miller, xác định cực ngõ vào và cực ngõ ra của tầng CE và CS (Fig. 11.29a) **có kể đến điện trở ra $r_O$** của transistor.

<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 460 155" width="460" height="155">
  <g stroke="currentColor" fill="none" stroke-width="1.5" font-family="sans-serif" font-size="11">
    <text x="230" y="16" text-anchor="middle" fill="currentColor" stroke="none" font-size="12" font-weight="bold">Mạch tương đương cao tần CS có CGD, CGS, CDB, rO (Fig. 11.29c)</text>
    <circle cx="42" cy="58" r="2.8"/><text x="34" y="62" text-anchor="end" fill="currentColor" stroke="none">vin</text>
    <path d="M45,58 L58,58 L63,52 L70,64 L77,52 L84,64 L89,58 L145,58"/>
    <text x="73" y="45" text-anchor="middle" fill="currentColor" stroke="none">RS</text>
    <!-- CGS -->
    <circle cx="122" cy="58" r="2.5" fill="currentColor"/>
    <line x1="122" y1="58" x2="122" y2="86"/><line x1="112" y1="86" x2="132" y2="86"/><line x1="112" y1="93" x2="132" y2="93"/><line x1="122" y1="93" x2="122" y2="124"/>
    <text x="106" y="94" text-anchor="end" fill="currentColor" stroke="none">CGS</text>
    <!-- CGD -->
    <line x1="145" y1="58" x2="180" y2="58"/>
    <line x1="180" y1="47" x2="180" y2="69"/><line x1="188" y1="47" x2="188" y2="69"/>
    <line x1="188" y1="58" x2="245" y2="58"/>
    <text x="184" y="41" text-anchor="middle" fill="currentColor" stroke="none">CGD (Cμ)</text>
    <!-- gm vgs -->
    <circle cx="245" cy="90" r="14"/>
    <line x1="245" y1="58" x2="245" y2="76"/><line x1="245" y1="104" x2="245" y2="124"/>
    <line x1="245" y1="82" x2="245" y2="96"/><polygon points="245,99 242,93 248,93" fill="currentColor"/>
    <text x="263" y="94" fill="currentColor" stroke="none">gm·vgs</text>
    <!-- rO || RL -->
    <line x1="245" y1="58" x2="405" y2="58"/>
    <path d="M318,58 L318,70 L324,75 L312,82 L324,89 L312,96 L318,101 L318,124"/>
    <text x="328" y="94" fill="currentColor" stroke="none">RL||rO</text>
    <!-- CDB -->
    <line x1="382" y1="58" x2="382" y2="86"/><line x1="372" y1="86" x2="392" y2="86"/><line x1="372" y1="93" x2="392" y2="93"/><line x1="382" y1="93" x2="382" y2="124"/>
    <text x="396" y="94" fill="currentColor" stroke="none">CDB</text>
    <circle cx="408" cy="58" r="2.8"/><text x="416" y="62" fill="currentColor" stroke="none">vout</text>
    <line x1="122" y1="124" x2="382" y2="124"/>
    <line x1="252" y1="124" x2="252" y2="136"/><line x1="240" y1="136" x2="264" y2="136"/>
  </g>
</svg>

> **Question #1: Công thức ωp,in và ωp,out khi có rO**
>
> Viết biểu thức cực vào và cực ra cho cả tầng CE và CS (đặt $R'_L = R_L \parallel r_O$).

> **Answer #1: Công thức ωp,in và ωp,out khi có rO**
>
> Gọi $R'_L = R_L \parallel r_O$, độ lợi tần thấp là $A_v = -g_m R'_L$.
>
> - **Tầng CE:**
>
> $$\omega_{p,in} = \frac{1}{(R_S \parallel r_\pi)\left[C_\pi + (1 + g_m R'_L) C_\mu\right]}, \quad \omega_{p,out} = \frac{1}{R'_L\left[C_{CS} + \left(1 + \frac{1}{g_m R'_L}\right) C_\mu\right]}$$
>
> - **Tầng CS** ($r_\pi \to \infty$):
>
> $$\omega_{p,in} = \frac{1}{R_S\left[C_{GS} + (1 + g_m R'_L) C_{GD}\right]}, \quad \omega_{p,out} = \frac{1}{R'_L\left[C_{DB} + \left(1 + \frac{1}{g_m R'_L}\right) C_{GD}\right]}$$

#### Đề bài

**Bài 11.39 (Razavi, tr. 595 / PDF 596):** Tầng CS (Fig. 11.29a) có $R_S = 200\ \Omega$, $R_D = 1\text{ k}\Omega$, $I_{D1} = 1\text{ mA}$, $C_{GS} = 50\text{ fF}$, $C_{GD} = 10\text{ fF}$, $C_{DB} = 15\text{ fF}$, và $V_{GS}-V_{TH} = 200\text{ mV}$. Tìm các điểm cực bằng:
(a) Xấp xỉ Miller.
(b) Hàm truyền chính xác Eq. (11.70): $\frac{V_{out}}{V_{in}}(s) = \frac{(C_{GD} s - g_m) R_D}{a s^2 + b s + 1}$.

> **Question #1: So sánh kết quả Miller và nghiệm chính xác**
>
> Tính $f_{p,in}, f_{p,out}$ theo Miller và $f_{p1}, f_{p2}, f_z$ theo phương trình chính xác, rồi nhận xét.

> **Answer #1: So sánh kết quả Miller và nghiệm chính xác**
>
> Hỗ dẫn: $g_m = \frac{2I_D}{V_{GS}-V_{TH}} = \frac{2\text{ mA}}{0.2\text{ V}} = 10\text{ mS} \Rightarrow g_m R_D = 10$.
>
> **(a) Xấp xỉ Miller:**
>
> - $C_{in} = C_{GS} + (1 + g_m R_D) C_{GD} = 50 + 11(10) = 160\text{ fF}$
> - $C_{out} = C_{DB} + \left(1 + \frac{1}{g_m R_D}\right) C_{GD} = 15 + 1.1(10) = 26\text{ fF}$
> - $f_{p,in} = \frac{1}{2\pi R_S C_{in}} \approx 4.97\text{ GHz}$, $\quad f_{p,out} = \frac{1}{2\pi R_D C_{out}} \approx 6.12\text{ GHz}$
>
> **(b) Hàm truyền chính xác (Eq. 11.70):**
>
> - $a = R_S R_D (C_{GS} C_{GD} + C_{DB} C_{GD} + C_{GS} C_{DB}) = 2.80\times 10^{-22}\text{ s}^2$
> - $b = (1 + g_m R_D) C_{GD} R_S + R_S C_{GS} + R_D (C_{GD} + C_{DB}) = 5.70\times 10^{-11}\text{ s}$
> - Giải $a s^2 + b s + 1 = 0$ được: **$f_{p1} \approx 3.09\text{ GHz}$**, **$f_{p2} \approx 29.31\text{ GHz}$**, và zero **$f_z = \frac{g_m}{2\pi C_{GD}} \approx 159.2\text{ GHz}$**.
>
> *Nhận xét:* Hai cực Miller nằm khá gần nhau nên Miller cho kết quả lệch rõ so với cực trội chính xác ($4.97$ và $6.12\text{ GHz}$ so với $3.09\text{ GHz}$).

#### Đề bài

**Bài 11.40 (Razavi, Fig. 11.81, tr. 595–596 / PDF 596–597):** Tầng CE dùng tải nguồn dòng lý tưởng ($R_L \to \infty$), $V_A = \infty$, điện trở nguồn $R_S$. Tìm các điểm cực bằng (a) xấp xỉ Miller và (b) hàm truyền chính xác Eq. (11.70).

> **Question #1: So sánh hai phương pháp khi RL → ∞**
>
> Chứng minh kết quả thú vị khi lấy giới hạn $R_L \to \infty$!

> **Answer #1: So sánh hai phương pháp khi RL → ∞**
>
> - **(a) Theo Miller:** Khi $R_L \to \infty$, độ lợi $A_v = -g_m R_L \to -\infty$ nên $C_{in} \to \infty \Rightarrow \omega_{p,in} = 0$, và $\omega_{p,out} = \frac{1}{R_L(C_{CS} + C_\mu)} = 0$.
> - **(b) Theo hàm truyền chính xác Eq. (11.70):** Chia tử và mẫu cho $R_L$ rồi cho $R_L \to \infty$ (đặt $R_{Thev} = R_S \parallel r_\pi$):
>
> $$\omega_{p1} = 0, \quad \omega_{p2} = \frac{g_m C_\mu R_{Thev} + C_\mu + C_{CS}}{R_{Thev}(C_\pi C_\mu + C_{CS} C_\mu + C_\pi C_{CS})}$$
>
> Chỉ có **một** cực ở gốc tọa độ ($\omega_{p1} = 0$); cực thứ hai vẫn **hữu hạn** và khác 0 (Miller đánh giá sai cực thứ hai khi tải là nguồn dòng lý tưởng).

### Thiết kế theo yêu cầu cực và băng thông

#### Đề bài

**Bài 11.52 (Razavi, Design Problem, tr. 598 / PDF 599):** Dùng kết quả Bài 11.9 và 11.10, thiết kế mạch khuếch đại 2 tầng CS giống nhau (Fig. 11.63) đạt độ lợi tổng $A_{vT} = 20$ và băng thông $-3\text{ dB}$ bằng $1\text{ GHz}$. Biết mỗi tầng có dòng $I_D = 1\text{ mA}$, $C_L = 50\text{ fF}$, và $\mu_n C_{ox} = 100\ \mu\text{A/V}^2$.

> **Question #1: Thiết kế RD, gm và W/L của mỗi tầng**
>
> Tính độ lợi mỗi tầng, tần số cực đơn tầng, $R_D$, $g_m$ và $W/L$.

> **Answer #1: Thiết kế RD, gm và W/L của mỗi tầng**
>
> - Độ lợi mỗi tầng: $A_{v1} = \sqrt{20} \approx 4.472$.
> - Cực của mỗi tầng (từ Bài 11.10):
>
> $$f_0 = \frac{f_{-3\text{dB}}}{\sqrt{\sqrt{2}-1}} = \frac{1\text{ GHz}}{0.6436} \approx 1.554\text{ GHz}$$
>
> - Từ $f_0 = \frac{1}{2\pi R_D C_L}$:
>
> $$R_D = \frac{1}{2\pi(1.554\times 10^9)(50\times 10^{-15})} \approx 2.05\text{ k}\Omega$$
>
> - $g_m = \frac{A_{v1}}{R_D} = \frac{4.472}{2049} \approx 2.18\text{ mS}$.
> - $\frac{W}{L} = \frac{g_m^2}{2\mu_n C_{ox} I_D} = \frac{(2.183\times 10^{-3})^2}{2\times 100\times 10^{-6}\times 10^{-3}} \approx 23.83$.

#### Đề bài

**Bài 11.53 (Razavi, Fig. 11.92, tr. 598–599 / PDF 599–600):** Thiết kế tầng CE có $R_B$ ở cực B và $R_C$ ở cực C đạt cực ngõ vào $f_{p,in} = 500\text{ MHz}$ và cực ngõ ra $f_{p,out} = 2\text{ GHz}$. Cho $I_C = 1\text{ mA}$, $C_\pi = 20\text{ fF}$, $C_\mu = 5\text{ fF}$, $C_{CS} = 10\text{ fF}$, $V_A = \infty$, $V_T = 26\text{ mV}$. Dùng định lý Miller xác định $R_C$ và $R_B$ để tối đa độ lợi tần thấp.

> **Question #1: Thiết kế RC và RB bằng định lý Miller**
>
> Tính $R_C$ từ $f_{p,out}$ (lặp để tính $C_{out}$ chính xác), suy ra $|A_v|$ và $R_B$ từ $f_{p,in}$.

> **Answer #1: Thiết kế RC và RB bằng định lý Miller**
>
> Hỗ dẫn: $g_m = \frac{I_C}{V_T} = \frac{1\text{ mA}}{26\text{ mV}} \approx 38.46\text{ mS}$.
>
> 1. **Tính $R_C$ từ cực ngõ ra** ($f_{p,out} = 2\text{ GHz}$): xấp xỉ ban đầu $C_{out} \approx C_{CS} + C_\mu = 15\text{ fF} \Rightarrow R_C \approx 5.31\text{ k}\Omega$. Lặp một bước với $C_{out} = C_{CS} + \left(1 + \frac{1}{g_m R_C}\right) C_\mu \approx 15.02\text{ fF}$:
>
> $$R_C = \frac{1}{2\pi(2\times 10^9)(15.02\times 10^{-15})} \approx 5.30\text{ k}\Omega \Rightarrow |A_v| = g_m R_C \approx 203.7$$
>
> 2. **Tính $R_B$ từ cực ngõ vào** ($f_{p,in} = 500\text{ MHz}$):
>
> $$C_{in} = C_\pi + (1 + |A_v|) C_\mu = 20 + 204.7(5) \approx 1043.6\text{ fF} \approx 1.04\text{ pF}$$
>
> $$R_B \parallel r_\pi = \frac{1}{2\pi(500\times 10^6)(1.044\times 10^{-12})} \approx 305\ \Omega$$
>
> Với $\beta$ lớn ($r_\pi \gg 305\ \Omega$), **$R_B \approx 305\ \Omega$**. *(Nếu cho cụ thể $\beta = 100 \Rightarrow r_\pi = 2.6\text{ k}\Omega$ thì $R_B \approx 345\ \Omega$.)*
