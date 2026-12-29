# Điện tử tương tự I

## Chương 12: Hồi tiếp (Feedback)

*Nguồn bài tập: Fundamentals of Microelectronics – Behzad Razavi, Chapter 12 (tr. 668–682 / PDF 669–683).*

> **Quy đổi thuật ngữ Razavi ↔ Slide môn học:**
> - **Voltage-Voltage** (Razavi 12.6.1) = **Voltage-Series** (slide): $Z_{in}$ tăng, $Z_{out}$ giảm.
> - **Voltage-Current** (Razavi 12.6.2) = **Voltage-Shunt** (slide): $Z_{in}$ giảm, $Z_{out}$ giảm.
> - **Current-Voltage** (Razavi 12.6.3) = **Current-Series** (slide): $Z_{in}$ tăng, $Z_{out}$ tăng.
> - **Current-Current** (Razavi 12.6.4) = **Current-Shunt** (slide): $Z_{in}$ giảm, $Z_{out}$ tăng.

### Tính chất cơ bản của hồi tiếp âm (Gain, độ nhạy, băng thông)

#### Đề bài

**Bài 12.6 (Razavi, Fig. 12.3, tr. 604 & 668 / PDF 605 & 669):** Trong mạch khuếch đại không đảo có hồi tiếp âm dùng op-amp lý tưởng ($A_1 = 500$), tỷ số điện trở $R_1 / R_2 = 7$, tín hiệu vào hình sin có biên độ đỉnh $V_{in} = 2\text{ mV}$. Tính biên độ sóng ngõ ra $V_{out}$ và sóng hồi tiếp $V_F$.

<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 360 155" width="360" height="155">
  <g stroke="currentColor" fill="none" stroke-width="1.5" stroke-linecap="round" font-family="sans-serif" font-size="12">
    <text x="180" y="18" text-anchor="middle" fill="currentColor" stroke="none" font-weight="bold">Mạch hồi tiếp âm Voltage-Series (Fig. 12.3)</text>
    <!-- Op-amp -->
    <polygon points="145,42 145,98 205,70"/>
    <text x="152" y="61" fill="currentColor" stroke="none">+</text>
    <text x="152" y="85" fill="currentColor" stroke="none">−</text>
    <text x="169" y="74" text-anchor="middle" fill="currentColor" stroke="none">A1</text>
    <!-- Vin -->
    <line x1="75" y1="57" x2="145" y2="57"/>
    <circle cx="72" cy="57" r="3"/><text x="64" y="61" text-anchor="end" fill="currentColor" stroke="none">Vin</text>
    <!-- Vout -->
    <line x1="205" y1="70" x2="295" y2="70"/>
    <circle cx="298" cy="70" r="3"/><text x="306" y="74" fill="currentColor" stroke="none">Vout</text>
    <!-- R1, R2 -->
    <circle cx="255" cy="70" r="2.5" fill="currentColor"/>
    <path d="M255,70 L255,76 L261,80 L249,86 L261,92 L249,98 L255,102 L255,108"/>
    <text x="266" y="92" fill="currentColor" stroke="none">R1</text>
    <circle cx="255" cy="108" r="2.5" fill="currentColor"/>
    <path d="M255,108 L255,114 L261,118 L249,124 L261,130 L249,136 L255,140 L255,144"/>
    <text x="266" y="130" fill="currentColor" stroke="none">R2</text>
    <line x1="244" y1="144" x2="266" y2="144"/>
    <!-- VF hồi tiếp -->
    <path d="M255,108 L120,108 L120,82 L145,82"/>
    <text x="190" y="102" text-anchor="middle" fill="currentColor" stroke="none">VF</text>
  </g>
</svg>

> **Question #1: Tính Vout, VF và sai số đầu vào**
>
> Tính hệ số hồi tiếp $K = \beta$, độ lợi vòng lặp $KA_1$, $V_{out}$ và $V_F$.

> **Answer #1: Tính Vout, VF và sai số đầu vào**
>
> - Hệ số hồi tiếp: $K = \frac{R_2}{R_1 + R_2} = \frac{1}{R_1/R_2 + 1} = \frac{1}{8} = 0.125$.
> - Độ lợi vòng lặp (loop gain): $K A_1 = 0.125 \times 500 = 62.5$.
> - Điện áp ngõ ra:
>
> $$V_{out} = V_{in} \cdot \frac{A_1}{1 + K A_1} = 2\text{ mV} \times \frac{500}{63.5} \approx 15.75\text{ mV}$$
>
> - Điện áp hồi tiếp:
>
> $$V_F = K V_{out} = 0.125 \times 15.748 \approx 1.969\text{ mV}$$
>
> *(Sai số $V_e = V_{in} - V_F \approx 0.0315\text{ mV}$ rất nhỏ — minh họa nguyên lý $V_F \approx V_{in}$ khi $K A_1 \gg 1$.)*

#### Đề bài

**Bài 12.7 (Razavi, tr. 668 / PDF 669):** Giả sử độ lợi vòng hở $A_1$ trong hệ hồi tiếp âm (Fig. 12.1) thay đổi $20\%$. Tìm độ lợi vòng lặp $K A_1$ tối thiểu để độ lợi vòng kín chỉ thay đổi dưới $1\%$.

> **Question #1: Tính loop gain tối thiểu để ổn định độ lợi**
>
> Dùng công thức giảm độ nhạy (gain desensitization) để tìm $(K A_1)_{\min}$.

> **Answer #1: Tính loop gain tối thiểu để ổn định độ lợi**
>
> Theo công thức độ nhạy tương đối:
>
> $$\frac{\Delta A_f}{A_f} \approx \frac{1}{1 + K A_1} \cdot \frac{\Delta A_1}{A_1}$$
>
> Thay $\Delta A_1 / A_1 = 20\%$ và yêu cầu $\Delta A_f / A_f < 1\%$:
>
> $$1 + K A_1 > \frac{20\%}{1\%} = 20 \Rightarrow K A_1 > 19$$

#### Đề bài

**Bài 12.9 (Razavi, tr. 669 / PDF 670):** Định nghĩa băng thông $-1\text{ dB}$ là tần số mà độ lợi giảm $10\%$ (tức biên độ còn $0.9$ giá trị DC). Xét hệ bậc 1 vòng hở $H(s) = \frac{A_0}{1 + s/\omega_0}$ và vòng kín $H_{cl}(s) = \frac{A_0/(1+KA_0)}{1 + s/[\omega_0(1+KA_0)]}$. Hỏi băng thông $-1\text{ dB}$ có tăng đúng $(1 + K A_0)$ lần sau khi hồi tiếp âm không?

> **Question #1: Chứng minh tỷ lệ tăng băng thông −1 dB**
>
> Tính $\omega_{-1\text{dB}}$ của hai hệ và so sánh.

> **Answer #1: Chứng minh tỷ lệ tăng băng thông −1 dB**
>
> Tại biên độ giảm còn $0.9$ lần DC:
>
> $$\frac{1}{\sqrt{1 + (\omega/\omega_p)^2}} = 0.9 \Rightarrow \omega_{-1\text{dB}} = \omega_p \sqrt{\frac{1}{0.81} - 1} \approx 0.484\,\omega_p$$
>
> - Vòng hở ($\omega_p = \omega_0$): $\omega_{-1\text{dB,open}} \approx 0.484\,\omega_0$.
> - Vòng kín ($\omega_p = \omega_0(1 + K A_0)$): $\omega_{-1\text{dB,closed}} \approx 0.484\,\omega_0(1 + K A_0)$.
>
> **Kết luận: Có** — băng thông $-1\text{ dB}$ (cũng như $-3\text{ dB}$) đều tăng đúng **$(1 + K A_0)$ lần** nhờ hồi tiếp âm!

### Nhận diện kiểu hồi tiếp và cực tính âm/dương

#### Đề bài

**Bài 12.18 & 12.19 (Razavi, Fig. 12.83 & 12.84, tr. 671 / PDF 672):** Xác định đại lượng **lấy mẫu ở ngõ ra (sense)** và đại lượng **trả về ở ngõ vào (return)** — tương ứng 4 kiểu hồi tiếp — cho các mạch tiêu biểu trong Fig. 12.83 (bộ vi sai + tầng $M_3$) và Fig. 12.84 ($M_1$–$M_2$ nối tiếp).

> **Question #1: Phân loại Sense / Return của Fig. 12.83(a), (b), (c), (e)**
>
> Xác định kiểu hồi tiếp theo cả hai cách gọi (Razavi và Slide).

> **Answer #1: Phân loại Sense / Return của Fig. 12.83(a), (b), (c), (e)**
>
> - **(a)** ($V_{out}$ nối trực tiếp về cực G của $M_2$): Lấy mẫu **điện áp** ($V_{out}$), trả về **điện áp** (nối tiếp tại G của $M_2$) $\Rightarrow$ **Voltage-Voltage (Voltage-Series)**.
> - **(b)** (cực D của $M_3$ nối $R_1$ xuống đất, lấy $V_{out}$ trên $R_1$ và đưa về G của $M_2$): Lấy mẫu **điện áp**, trả về **điện áp** $\Rightarrow$ **Voltage-Voltage (Voltage-Series)**.
> - **(c)** (lấy dòng $I_{out}$ chảy qua $R_1$ thành áp đưa về G của $M_2$): Lấy mẫu **dòng điện** ($I_{out}$), trả về **điện áp** $\Rightarrow$ **Current-Voltage (Current-Series)**.
> - **(e)** ($V_{out}$ qua cầu phân áp $R_1, R_2$ đưa về G của $M_2$): Lấy mẫu **điện áp**, trả về **điện áp** $\Rightarrow$ **Voltage-Voltage (Voltage-Series)**.

> **Question #2: Phân loại Sense / Return của Fig. 12.84(a), (b), (c)**
>
> Nhắc lại: $M_1$ có $V_{in}$ vào cực G và hồi tiếp trả về **cực S** của $M_1$ (hiệu áp $V_{GS1} = V_{in} - V_{S1}$).

> **Answer #2: Phân loại Sense / Return của Fig. 12.84(a), (b), (c)**
>
> - **(a)** ($V_{out}$ từ cực S của $M_2$ nối thẳng về cực S của $M_1$): Lấy mẫu **điện áp** ($V_{out}$), trả về **điện áp** $\Rightarrow$ **Voltage-Voltage (Voltage-Series)**.
> - **(b)** ($V_{out}$ trên $R_1$ nối về cực S của $M_1$): Lấy mẫu **điện áp**, trả về **điện áp** $\Rightarrow$ **Voltage-Voltage (Voltage-Series)**.
> - **(c)** (lấy dòng $I_{out}$ chảy qua $R_1$ tạo áp $I_{out}R_1$ đưa về cực S của $M_1$): Lấy mẫu **dòng điện**, trả về **điện áp** $\Rightarrow$ **Current-Voltage (Current-Series)**.

#### Đề bài

**Bài 12.22 (Razavi, Fig. 12.87, tr. 672 / PDF 673):** Xác định cực tính hồi tiếp (**âm** hay **dương**) trong 4 mạch (a)–(d) của Fig. 12.87 bằng cách theo dõi dấu biến thiên quanh vòng lặp (giả sử tăng $V_{in}$).

<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 560 155" width="560" height="155">
  <g stroke="currentColor" fill="none" stroke-width="1.4" stroke-linecap="round" font-family="sans-serif" font-size="11">
    <text x="280" y="16" text-anchor="middle" fill="currentColor" stroke="none" font-size="12" font-weight="bold">Kiểm tra cực tính hồi tiếp âm / dương (Fig. 12.87)</text>
    <!-- (a) M1 NMOS CS, M2 PMOS CS (return to S1) -->
    <g transform="translate(30,36)">
      <text x="55" y="10" text-anchor="middle" fill="currentColor" stroke="none" font-weight="bold">(a)</text>
      <text x="5" y="55" fill="currentColor" stroke="none">Vin→RS→G1</text>
      <text x="5" y="72" fill="currentColor" stroke="none">D1→G2 (PMOS)</text>
      <text x="5" y="89" fill="currentColor" stroke="none">D2(Vout)→S1</text>
    </g>
    <!-- (b) M1 NMOS CS, M2 NMOS CS (return to S1) -->
    <g transform="translate(170,36)">
      <text x="55" y="10" text-anchor="middle" fill="currentColor" stroke="none" font-weight="bold">(b)</text>
      <text x="5" y="55" fill="currentColor" stroke="none">Vin→RS→G1</text>
      <text x="5" y="72" fill="currentColor" stroke="none">D1→G2 (NMOS)</text>
      <text x="5" y="89" fill="currentColor" stroke="none">D2(Vout)→S1</text>
    </g>
    <!-- (c) M1 NMOS CS, M2 PMOS CG (return to S1) -->
    <g transform="translate(310,36)">
      <text x="55" y="10" text-anchor="middle" fill="currentColor" stroke="none" font-weight="bold">(c)</text>
      <text x="5" y="55" fill="currentColor" stroke="none">Vin→RS→G1</text>
      <text x="5" y="72" fill="currentColor" stroke="none">D1→S2 (CG)</text>
      <text x="5" y="89" fill="currentColor" stroke="none">D2(Vout)→S1</text>
    </g>
    <!-- (d) M1 NMOS CG, M2 PMOS CS (return to S1) -->
    <g transform="translate(445,36)">
      <text x="55" y="10" text-anchor="middle" fill="currentColor" stroke="none" font-weight="bold">(d)</text>
      <text x="5" y="55" fill="currentColor" stroke="none">Vin→RS→S1(CG)</text>
      <text x="5" y="72" fill="currentColor" stroke="none">D1→G2 (CS)</text>
      <text x="5" y="89" fill="currentColor" stroke="none">D2(Vout)→S1</text>
    </g>
    <text x="280" y="144" text-anchor="middle" fill="currentColor" stroke="none" font-size="10">Mẹo: khi tăng V_in, nếu V_return làm GIẢM |V_GS1| thì là hồi tiếp ÂM; làm TĂNG |V_GS1| thì là hồi tiếp DƯƠNG.</text>
  </g>
</svg>

> **Question #1: Kết luận cực tính hồi tiếp của (a), (b), (c), (d)**
>
> Theo dõi chuỗi dấu từ $V_{in}$ qua $M_1, M_2$ quay về cực $S_1$ và kết luận hồi tiếp âm hay dương.

> **Answer #1: Kết luận cực tính hồi tiếp của (a), (b), (c), (d)**
>
> - **(a)** ($M_1$ CS đảo, $M_2$ PMOS Source Follower không đảo): $V_{G1} \uparrow \Rightarrow V_{D1} \downarrow \Rightarrow V_{S2}(V_{out}) \downarrow \Rightarrow V_{S1} \downarrow \Rightarrow V_{GS1} = V_{G1}-V_{S1} \uparrow$ $\Rightarrow$ **Hồi tiếp DƯƠNG**.
> - **(b)** ($M_1$ CS đảo, $M_2$ NMOS CS đảo): $V_{G1} \uparrow \Rightarrow V_{D1} \downarrow \Rightarrow V_{D2}(V_{out}) \uparrow \Rightarrow V_{S1} \uparrow \Rightarrow V_{GS1} \downarrow$ $\Rightarrow$ **Hồi tiếp ÂM**.
> - **(c)** ($M_1$ CS đảo, $M_2$ CG không đảo): $V_{G1} \uparrow \Rightarrow V_{D1} \downarrow \Rightarrow V_{D2}(V_{out}) \downarrow \Rightarrow V_{S1} \downarrow \Rightarrow V_{GS1} \uparrow$ $\Rightarrow$ **Hồi tiếp DƯƠNG**.
> - **(d)** ($M_1$ CG không đảo, $M_2$ CS đảo): $V_{S1} \uparrow \Rightarrow V_{D1} \uparrow \Rightarrow V_{D2}(V_{out}) \downarrow \Rightarrow V_{S1}$ được kéo xuống (chống lại $\uparrow$) $\Rightarrow$ **Hồi tiếp ÂM**.

*(Quy tắc nhớ nhanh: tổng số dấu đảo pha trong vòng lặp là **lẻ** $\Rightarrow$ hồi tiếp **âm**, **chẵn** $\Rightarrow$ hồi tiếp **dương**.)*

### Phân tích 4 kiểu hồi tiếp ($A_f, Z_{if}, Z_{of}$)

#### Đề bài

**Bài 12.25 & 12.26 (Razavi, Fig. 12.88 & 12.89, tr. 672–673 / PDF 673–674):** Xét mạch hồi tiếp **Voltage-Series** (Voltage-Voltage) trên tầng CS có $R_1 + R_2 \gg R_D$ ($\lambda \ne 0$).
- **Bài 12.25 (Fig. 12.88):** Hồi tiếp qua cầu phân áp điện trở $R_1, R_2$ về cực nguồn $M_1$.
- **Bài 12.26 (Fig. 12.89):** Hồi tiếp qua cầu phân áp tụ $C_1, C_2$ rất nhỏ về cực nguồn $M_1$.

Tính độ lợi vòng kín $A_f$ và trở kháng vào/ra $Z_{if}, Z_{of}$.

<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 420 185" width="420" height="185">
  <g stroke="currentColor" fill="none" stroke-width="1.5" stroke-linecap="round" font-family="sans-serif" font-size="12">
    <!-- 12.25 -->
    <text x="105" y="18" text-anchor="middle" fill="currentColor" stroke="none" font-weight="bold">Fig. 12.88 (R1, R2)</text>
    <line x1="80" y1="34" x2="128" y2="34" stroke-width="2.2"/><text x="134" y="38" fill="currentColor" stroke="none">VDD</text>
    <path d="M104,34 L104,44 L110,49 L98,55 L110,61 L98,67 L104,72 L104,98"/>
    <text x="92" y="60" text-anchor="end" fill="currentColor" stroke="none">RD</text>
    <circle cx="104" cy="82" r="2.5" fill="currentColor"/>
    <line x1="104" y1="82" x2="174" y2="82"/><circle cx="177" cy="82" r="3"/><text x="184" y="86" fill="currentColor" stroke="none">Vout</text>
    <line x1="83" y1="94" x2="83" y2="122" stroke-width="2.2"/><line x1="83" y1="98" x2="104" y2="98"/><line x1="83" y1="118" x2="104" y2="118"/>
    <line x1="50" y1="108" x2="83" y2="108"/><circle cx="47" cy="108" r="3"/><text x="40" y="112" text-anchor="end" fill="currentColor" stroke="none">Vin</text>
    <!-- R1, R2 -->
    <circle cx="150" cy="82" r="2.5" fill="currentColor"/>
    <path d="M150,82 L150,90 L156,94 L144,100 L156,106 L144,112 L150,116 L150,126"/>
    <text x="160" y="106" fill="currentColor" stroke="none">R1</text>
    <circle cx="150" cy="126" r="2.5" fill="currentColor"/>
    <line x1="104" y1="118" x2="104" y2="126"/><line x1="104" y1="126" x2="150" y2="126"/>
    <path d="M150,126 L150,134 L156,138 L144,144 L156,150 L144,156 L150,160 L150,170"/>
    <text x="160" y="152" fill="currentColor" stroke="none">R2</text>
    <line x1="138" y1="170" x2="162" y2="170"/>
    <!-- 12.26 -->
    <text x="315" y="18" text-anchor="middle" fill="currentColor" stroke="none" font-weight="bold">Fig. 12.89 (C1, C2)</text>
    <line x1="290" y1="34" x2="338" y2="34" stroke-width="2.2"/><text x="344" y="38" fill="currentColor" stroke="none">VDD</text>
    <path d="M314,34 L314,44 L320,49 L308,55 L320,61 L308,67 L314,72 L314,98"/>
    <text x="302" y="60" text-anchor="end" fill="currentColor" stroke="none">RD</text>
    <circle cx="314" cy="82" r="2.5" fill="currentColor"/>
    <line x1="314" y1="82" x2="384" y2="82"/><circle cx="387" cy="82" r="3"/><text x="394" y="86" fill="currentColor" stroke="none">Vout</text>
    <line x1="293" y1="94" x2="293" y2="122" stroke-width="2.2"/><line x1="293" y1="98" x2="314" y2="98"/><line x1="293" y1="118" x2="314" y2="118"/>
    <line x1="260" y1="108" x2="293" y2="108"/><circle cx="257" cy="108" r="3"/><text x="250" y="112" text-anchor="end" fill="currentColor" stroke="none">Vin</text>
    <!-- C1, C2 -->
    <circle cx="360" cy="82" r="2.5" fill="currentColor"/>
    <line x1="360" y1="82" x2="360" y2="100"/><line x1="350" y1="100" x2="370" y2="100"/><line x1="350" y1="107" x2="370" y2="107"/><line x1="360" y1="107" x2="360" y2="126"/>
    <text x="374" y="106" fill="currentColor" stroke="none">C1</text>
    <circle cx="360" cy="126" r="2.5" fill="currentColor"/>
    <line x1="314" y1="118" x2="314" y2="126"/><line x1="314" y1="126" x2="360" y2="126"/>
    <line x1="360" y1="126" x2="360" y2="144"/><line x1="350" y1="144" x2="370" y2="144"/><line x1="350" y1="151" x2="370" y2="151"/><line x1="360" y1="151" x2="360" y2="170"/>
    <text x="374" y="152" fill="currentColor" stroke="none">C2</text>
    <line x1="348" y1="170" x2="372" y2="170"/>
  </g>
</svg>

> **Question #1: Tính Af, Zif, Zof của mạch hồi tiếp Voltage-Series**
>
> Viết $A_0, \beta$ (tức $K$), $R_{out,open}$, rồi suy ra $A_f, Z_{if}, Z_{of}$ cho cả 12.25 và 12.26.

> **Answer #1: Tính Af, Zif, Zof của mạch hồi tiếp Voltage-Series**
>
> Với $R_1 + R_2 \gg R_D$ (tương tự ở 12.26: trở kháng $C_1, C_2$ rất lớn):
> - Độ lợi vòng hở của tầng $M_1$ (không kể hồi tiếp, lấy $V_{out}$ không đảo? Chú ý $V_{in}$ vào G và hồi tiếp vào S nên $A_0 = g_m (R_D \parallel r_O)$!).
> - Hệ số hồi tiếp:
>   - **Bài 12.25:** $K = \beta = \frac{R_2}{R_1 + R_2}$.
>   - **Bài 12.26:** $K = \beta = \frac{1/(sC_2)}{1/(sC_1) + 1/(sC_2)} = \frac{C_1}{C_1 + C_2}$.
> - Kết quả vòng kín (Voltage-Series):
>
> $$A_f = \frac{A_0}{1 + K A_0} = \frac{g_m (R_D \parallel r_O)}{1 + K g_m (R_D \parallel r_O)}$$
>
> $$Z_{if} = \infty \text{ (vì cổng G hở mạch ở tần thấp)}$$
>
> $$Z_{of} = \frac{R_D \parallel r_O}{1 + K g_m (R_D \parallel r_O)}$$

#### Đề bài

**Bài 12.31 & 12.32 (Razavi, Fig. 12.94, tr. 674 / PDF 675):** Mạch khuếch đại chuyển trở kháng (**Voltage-Shunt / Voltage-Current**) gồm tầng CG ($M_1, R_D$) + tầng Source Follower ($M_2, R_L$), hồi tiếp qua điện trở $R_F$ lớn từ $V_{out}$ về cực S của $M_1$ ($\lambda = 0$).
- **Bài 12.31:** Chứng minh hồi tiếp âm, tính $R_0 = V_{out}/I_{in}$ vòng hở và $R_{f,closed} = V_{out}/I_{in}$ vòng kín.
- **Bài 12.32:** Tính trở kháng vào/ra vòng kín $Z_{if}$ và $Z_{of}$.

<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 340 205" width="340" height="205">
  <g stroke="currentColor" fill="none" stroke-width="1.5" stroke-linecap="round" font-family="sans-serif" font-size="12">
    <text x="170" y="18" text-anchor="middle" fill="currentColor" stroke="none" font-weight="bold">Mạch hồi tiếp Voltage-Shunt (Fig. 12.94)</text>
    <line x1="115" y1="34" x2="255" y2="34" stroke-width="2.2"/><text x="262" y="38" fill="currentColor" stroke="none">VDD</text>
    <!-- RD -->
    <path d="M135,34 L135,44 L141,49 L129,55 L141,61 L129,67 L135,72 L135,96"/>
    <text x="122" y="60" text-anchor="end" fill="currentColor" stroke="none">RD</text>
    <circle cx="135" cy="82" r="2.5" fill="currentColor"/>
    <line x1="135" y1="82" x2="208" y2="82"/>
    <!-- M1 CG -->
    <line x1="156" y1="92" x2="156" y2="120" stroke-width="2.2"/>
    <line x1="135" y1="96" x2="156" y2="96"/><line x1="135" y1="116" x2="156" y2="116"/>
    <line x1="156" y1="106" x2="178" y2="106"/><circle cx="181" cy="106" r="2.5" fill="currentColor"/>
    <text x="187" y="110" fill="currentColor" stroke="none">Vb</text>
    <text x="124" y="110" text-anchor="end" fill="currentColor" stroke="none">M1</text>
    <!-- Iin -->
    <line x1="135" y1="116" x2="135" y2="144"/>
    <circle cx="135" cy="134" r="2.5" fill="currentColor"/>
    <line x1="92" y1="134" x2="135" y2="134"/><line x1="92" y1="134" x2="92" y2="144"/>
    <circle cx="92" cy="156" r="12"/><line x1="92" y1="163" x2="92" y2="149"/><polygon points="92,146 89,152 95,152" fill="currentColor"/>
    <text x="75" y="160" text-anchor="end" fill="currentColor" stroke="none">Iin</text>
    <line x1="92" y1="168" x2="92" y2="180"/><line x1="80" y1="180" x2="104" y2="180"/>
    <!-- M2 SF -->
    <line x1="230" y1="34" x2="230" y2="72"/>
    <line x1="208" y1="68" x2="208" y2="96" stroke-width="2.2"/>
    <line x1="208" y1="72" x2="230" y2="72"/><line x1="208" y1="92" x2="230" y2="92"/>
    <text x="239" y="86" fill="currentColor" stroke="none">M2</text>
    <!-- Vout + RL -->
    <line x1="230" y1="92" x2="230" y2="144"/>
    <circle cx="230" cy="134" r="2.5" fill="currentColor"/>
    <line x1="230" y1="134" x2="278" y2="134"/><circle cx="281" cy="134" r="3"/><text x="289" y="138" fill="currentColor" stroke="none">Vout</text>
    <path d="M230,144 L236,149 L224,155 L236,161 L224,167 L236,173 L230,177"/>
    <text x="242" y="164" fill="currentColor" stroke="none">RL</text>
    <line x1="218" y1="177" x2="242" y2="177"/>
    <!-- RF -->
    <line x1="135" y1="134" x2="162" y2="134"/>
    <path d="M162,134 L167,128 L173,140 L179,128 L185,140 L191,128 L196,134"/>
    <line x1="196" y1="134" x2="230" y2="134"/>
    <text x="179" y="152" text-anchor="middle" fill="currentColor" stroke="none">RF</text>
  </g>
</svg>

> **Question #1: Chứng minh cực tính và tính R0, Rf,closed, Zif, Zof**
>
> Viết biểu thức đầy đủ khi $R_F$ rất lớn và $\lambda = 0$.

> **Answer #1: Chứng minh cực tính và tính R0, Rf,closed, Zif, Zof**
>
> - **Cực tính:** $I_{in} \uparrow \Rightarrow I_{D1} \downarrow \Rightarrow V_{D1} \uparrow \Rightarrow V_{out} \uparrow \Rightarrow I_{RF} \uparrow$ (rút dòng khỏi nút S của $M_1$, chống lại $I_{in}$) $\Rightarrow$ **hồi tiếp âm**.
> - **Vòng hở** ($R_F \gg R_L, 1/g_{m1}$):
>   - Độ lợi chuyển trở kháng: $R_0 = \frac{v_{out}}{i_{in}} = R_D \cdot \frac{R_L}{1/g_{m2} + R_L} = \frac{g_{m2} R_L R_D}{1 + g_{m2} R_L}$
>   - $R_{in,open} = \frac{1}{g_{m1}}$, $\quad R_{out,open} = R_L \parallel \frac{1}{g_{m2}}$.
> - **Hệ số hồi tiếp:** $K = \beta = \frac{I_F}{V_{out}} = \frac{1}{R_F}$.
> - **Vòng kín** (Voltage-Shunt làm **giảm cả $Z_{in}$ lẫn $Z_{out}$**):
>
> $$R_{f,closed} = \frac{R_0}{1 + R_0 / R_F}, \quad Z_{if} = \frac{1/g_{m1}}{1 + R_0 / R_F}, \quad Z_{of} = \frac{R_L \parallel (1/g_{m2})}{1 + R_0 / R_F}$$

#### Đề bài

**Bài 12.40 (Razavi, Fig. 12.101, tr. 676 / PDF 677):** Xét mạch hồi tiếp BJT như hình vẽ ($V_A = \infty$, $R_M$ rất nhỏ, $R_F$ rất lớn).
(a) Coi ngõ ra là dòng điện $I_{out}$ (qua cực C của $Q_2$): tính độ lợi dòng vòng kín $I_{out}/I_{in}$ và $Z_{if}, Z_{of}$.
(b) Coi ngõ ra là điện áp $V_{out}$ (tại cực C của $Q_2$): tính $V_{out}/I_{in}$ và $Z_{if}, Z_{of}$.

<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 340 200" width="340" height="200">
  <g stroke="currentColor" fill="none" stroke-width="1.5" stroke-linecap="round" font-family="sans-serif" font-size="12">
    <text x="170" y="18" text-anchor="middle" fill="currentColor" stroke="none" font-weight="bold">Mạch hồi tiếp BJT (Fig. 12.101)</text>
    <line x1="115" y1="34" x2="250" y2="34" stroke-width="2.2"/><text x="257" y="38" fill="currentColor" stroke="none">VCC</text>
    <!-- RC -->
    <path d="M135,34 L135,44 L141,49 L129,55 L141,61 L129,67 L135,72 L135,102"/>
    <text x="122" y="60" text-anchor="end" fill="currentColor" stroke="none">RC</text>
    <circle cx="135" cy="84" r="2.5" fill="currentColor"/>
    <line x1="135" y1="84" x2="205" y2="84"/>
    <!-- Q1 CB -->
    <line x1="152" y1="98" x2="152" y2="132" stroke-width="2.2"/>
    <line x1="152" y1="106" x2="135" y2="102"/><line x1="152" y1="124" x2="135" y2="128"/>
    <polygon points="135,128 144,122 142,130" fill="currentColor"/>
    <line x1="152" y1="115" x2="174" y2="115"/><circle cx="177" cy="115" r="2.5" fill="currentColor"/>
    <text x="183" y="119" fill="currentColor" stroke="none">Vb</text>
    <text x="124" y="119" text-anchor="end" fill="currentColor" stroke="none">Q1</text>
    <!-- Iin -->
    <line x1="135" y1="128" x2="135" y2="158"/>
    <circle cx="135" cy="158" r="2.5" fill="currentColor"/>
    <line x1="65" y1="158" x2="135" y2="158"/>
    <circle cx="88" cy="158" r="11"/><line x1="82" y1="158" x2="94" y2="158"/><polygon points="97,158 91,155 91,161" fill="currentColor"/>
    <text x="61" y="162" text-anchor="end" fill="currentColor" stroke="none">Iin</text>
    <!-- RM & Q2 -->
    <path d="M225,34 L225,44 L231,49 L219,55 L231,61 L219,67 L225,72 L225,92"/>
    <text x="236" y="60" fill="currentColor" stroke="none">RM</text>
    <circle cx="225" cy="80" r="2.5" fill="currentColor"/>
    <line x1="225" y1="80" x2="275" y2="80"/><circle cx="278" cy="80" r="3"/><text x="286" y="84" fill="currentColor" stroke="none">Vout</text>
    <text x="218" y="90" text-anchor="end" fill="currentColor" stroke="none" font-size="10">Iout↓</text>
    <line x1="205" y1="90" x2="205" y2="124" stroke-width="2.2"/>
    <line x1="205" y1="98" x2="225" y2="92"/><line x1="205" y1="116" x2="225" y2="122"/>
    <polygon points="225,122 216,116 218,124" fill="currentColor"/>
    <text x="234" y="112" fill="currentColor" stroke="none">Q2</text>
    <!-- RF -->
    <line x1="225" y1="122" x2="225" y2="158"/>
    <line x1="135" y1="158" x2="162" y2="158"/>
    <path d="M162,158 L167,152 L173,164 L179,152 L185,164 L191,152 L196,158"/>
    <line x1="196" y1="158" x2="225" y2="158"/>
    <text x="179" y="176" text-anchor="middle" fill="currentColor" stroke="none">RF</text>
  </g>
</svg>

> **Question #1: Câu (a) – Ngõ ra dòng điện Iout**
>
> Nhận diện kiểu hồi tiếp và tính $I_{out}/I_{in}$, $Z_{if}$, $Z_{of}$.

> **Answer #1: Câu (a) – Ngõ ra dòng điện Iout**
>
> Hồi tiếp lấy mẫu dòng điện ($I_{E2} \approx I_{out}$) và trả về dòng điện qua $R_F$ vào cực E của $Q_1$ $\Rightarrow$ **Current-Current (Current-Shunt)**.
>
> - Vòng hở: $A_{I0} = g_{m2} R_C$ (với $R_C \ll r_{\pi 2}$), $R_{in,open} \approx 1/g_{m1}$.
> - Hệ số hồi tiếp: $K = 1$ (nếu $I_F = I_{E2}$ đi qua $R_F$ vào cực E của $Q_1$).
> - Vòng kín:
>
> $$\frac{I_{out}}{I_{in}} = \frac{g_{m2} R_C}{1 + g_{m2} R_C}, \quad Z_{if} = \frac{1/g_{m1}}{1 + g_{m2} R_C}, \quad Z_{of} = \infty \text{ (do } V_A = \infty\text{)}$$

> **Question #2: Câu (b) – Ngõ ra điện áp Vout**
>
> Từ kết quả câu (a), suy ra $V_{out}/I_{in}$ và $Z_{of}$.

> **Answer #2: Câu (b) – Ngõ ra điện áp Vout**
>
> Vì $R_M$ nối nối tiếp ở cực C của $Q_2$ (ngoài vòng hồi tiếp dòng điện) và $V_{out} = -I_{out} R_M$:
>
> $$\frac{V_{out}}{I_{in}} = -\frac{g_{m2} R_C R_M}{1 + g_{m2} R_C} \approx -R_M, \quad Z_{if} = \frac{1/g_{m1}}{1 + g_{m2} R_C}, \quad Z_{of} = R_M$$

#### Đề bài

**Bài 12.48 & 12.49 (Razavi, Fig. 12.109 & 12.110, tr. 678–679 / PDF 679–680):** Hai mạch khuếch đại chuyển trở kháng BJT (**Voltage-Shunt / Voltage-Current**) kinh điển:
- **Bài 12.49 (Fig. 12.110):** Một transistor BJT $Q_1$ có $R_C$ ở cực C và điện trở hồi tiếp $R_F$ nối từ cực C về cực B ($V_A < \infty$).
- **Bài 12.48 (Fig. 12.109):** Hai transistor $Q_1$ (CB) + $Q_2$ (EF) với hồi tiếp $R_F$ qua cầu phân áp $R_1, R_2$ ($V_A = \infty$).

<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 380 175" width="380" height="175">
  <g stroke="currentColor" fill="none" stroke-width="1.5" stroke-linecap="round" font-family="sans-serif" font-size="12">
    <text x="190" y="18" text-anchor="middle" fill="currentColor" stroke="none" font-weight="bold">Transimpedance Amplifier 1 BJT (Fig. 12.110)</text>
    <line x1="175" y1="34" x2="225" y2="34" stroke-width="2.2"/><text x="232" y="38" fill="currentColor" stroke="none">VCC</text>
    <path d="M200,34 L200,44 L206,49 L194,55 L206,61 L194,67 L200,72 L200,104"/>
    <text x="212" y="60" fill="currentColor" stroke="none">RC</text>
    <circle cx="200" cy="88" r="2.5" fill="currentColor"/>
    <line x1="200" y1="88" x2="275" y2="88"/><circle cx="278" cy="88" r="3"/><text x="286" y="92" fill="currentColor" stroke="none">Vout</text>
    <!-- RF -->
    <line x1="200" y1="88" x2="170" y2="88"/>
    <path d="M170,88 L165,82 L159,94 L153,82 L147,94 L141,82 L136,88"/>
    <line x1="136" y1="88" x2="128" y2="88"/><line x1="128" y1="88" x2="128" y2="120"/>
    <text x="153" y="76" text-anchor="middle" fill="currentColor" stroke="none">RF</text>
    <!-- Q1 -->
    <line x1="176" y1="102" x2="176" y2="138" stroke-width="2.2"/>
    <line x1="176" y1="112" x2="200" y2="104"/><line x1="176" y1="128" x2="200" y2="136"/>
    <polygon points="200,136 191,130 193,138" fill="currentColor"/>
    <text x="210" y="124" fill="currentColor" stroke="none">Q1</text>
    <line x1="200" y1="136" x2="200" y2="158"/><line x1="188" y1="158" x2="212" y2="158"/>
    <!-- Iin -->
    <circle cx="128" cy="120" r="2.5" fill="currentColor"/>
    <line x1="92" y1="120" x2="176" y2="120"/>
    <line x1="92" y1="120" x2="92" y2="128"/>
    <circle cx="92" cy="140" r="12"/><line x1="92" y1="147" x2="92" y2="133"/><polygon points="92,130 89,136 95,136" fill="currentColor"/>
    <text x="74" y="144" text-anchor="end" fill="currentColor" stroke="none">Iin</text>
    <line x1="92" y1="152" x2="92" y2="160"/><line x1="80" y1="160" x2="104" y2="160"/>
  </g>
</svg>

> **Question #1: Bài 12.49 – Phân tích hồi tiếp TIA 1 BJT có kể hiệu ứng tải của RF**
>
> Mở vòng theo đúng quy tắc Voltage-Shunt (mắc $R_F$ về mass ở cả ngõ vào lẫn ngõ ra) rồi tính $R_0$, $K$, $R_{f,closed}$, $Z_{if}$, $Z_{of}$.

> **Answer #1: Bài 12.49 – Phân tích hồi tiếp TIA 1 BJT có kể hiệu ứng tải của RF**
>
> Khi tính hiệu ứng tải của mạng hồi tiếp $R_F$ (bài toán Example 12.29):
> - Tại ngõ vào, $R_F$ song song với $r_\pi$: $R_{in,open} = r_\pi \parallel R_F$.
> - Tại ngõ ra, $R_F$ song song với $R_C \parallel r_O$: $R_{out,open} = R_C \parallel r_O \parallel R_F$.
> - Độ lợi vòng hở (transimpedance): $R_0 = -g_m R_{in,open} R_{out,open}$.
> - Hệ số hồi tiếp: $K = -1/R_F$ (tích $K R_0 = \frac{g_m R_{in,open} R_{out,open}}{R_F} > 0$).
> - Kết quả vòng kín:
>
> $$R_{f,closed} = \frac{-g_m (r_\pi \parallel R_F)(R_C \parallel r_O \parallel R_F)}{1 + K R_0}$$
>
> $$Z_{if} = \frac{r_\pi \parallel R_F}{1 + K R_0}, \quad Z_{of} = \frac{R_C \parallel r_O \parallel R_F}{1 + K R_0}$$

> **Question #2: Bài 12.48 – Hướng phân tích mạch Fig. 12.109 (CB + EF + R1, R2, RF)**
>
> Viết hệ số hồi tiếp $K$, $R_{in,open}$, $R_{out,open}$ và $R_0$ (có tính tải của $R_1, R_2, R_F$).

> **Answer #2: Bài 12.48 – Hướng phân tích mạch Fig. 12.109 (CB + EF + R1, R2, RF)**
>
> Mạng hồi tiếp gồm cầu phân áp $R_1, R_2$ nối nối tiếp điện trở $R_F$ từ nút giữa về cực E của $Q_1$:
> - Điện trở tải ở ngõ ra là $R_1 + R_2 \parallel R_F$, ở ngõ vào là $R_F + R_1 \parallel R_2$.
> - Hệ số hồi tiếp (áp $V_{out}$ chuyển thành dòng $I_F$ về cực E):
>
> $$K = \frac{R_2}{R_2(R_1 + R_F) + R_1 R_F}$$
>
> - Tương tự 12.49, áp dụng $R_{f,closed} = \frac{R_0}{1 + K R_0}$, $Z_{if} = \frac{R_{in,open}}{1 + K R_0}$, $Z_{of} = \frac{R_{out,open}}{1 + K R_0}$.

### Bài toán thiết kế mạch hồi tiếp

#### Đề bài

**Bài 12.71 (Razavi, Design Problem, tr. 682 / PDF 683):** Thiết kế mạch **Voltage-Series** dùng cặp vi sai có tải gương dòng PMOS (Example 12.15, Fig. 12.30) đạt $A_0 = 50$, $A_f = 4$, $I_{SS} = 0.5\text{ mA}$, $R_1 + R_2 \approx 10(r_{ON} \parallel r_{OP})$. Quy ước: $\mu_n C_{ox} = 100\ \mu\text{A/V}^2$, $\lambda_n = 0.1\text{ V}^{-1}$, $\lambda_p = 0.2\text{ V}^{-1}$.

> **Question #1: Thiết kế (W/L)1,2, R1 và R2**
>
> Tính $r_{ON} \parallel r_{OP}$, $g_{mN}$, $(W/L)_{1,2}$, hệ số $K$ và $R_1, R_2$.

> **Answer #1: Thiết kế (W/L)1,2, R1 và R2**
>
> Mỗi nhánh mang dòng $I_D = I_{SS}/2 = 0.25\text{ mA}$:
>
> $$r_{ON} = \frac{1}{0.1\times 0.25\text{ mA}} = 40\text{ k}\Omega, \quad r_{OP} = \frac{1}{0.2\times 0.25\text{ mA}} = 20\text{ k}\Omega \Rightarrow r_{ON}\parallel r_{OP} = 13.33\text{ k}\Omega$$
>
> - Từ $A_0 = g_{mN}(r_{ON}\parallel r_{OP}) = 50 \Rightarrow g_{mN} = 3.75\text{ mS}$.
> - $\left(\frac{W}{L}\right)_{1,2} = \frac{g_{mN}^2}{2\mu_n C_{ox} I_D} = \frac{(3.75\times 10^{-3})^2}{2\times 100\times 10^{-6}\times 0.25\times 10^{-3}} \approx 281.3$.
> - Từ $A_f = \frac{A_0}{1 + K A_0} = 4 \Rightarrow 1 + 50K = 12.5 \Rightarrow K = \frac{R_2}{R_1+R_2} = 0.23$.
> - Với $R_1 + R_2 = 10 \times 13.33\text{ k}\Omega = 133.3\text{ k}\Omega$:
>
> $$R_2 = 0.23 \times 133.3\text{ k}\Omega \approx 30.67\text{ k}\Omega, \quad R_1 = 133.3 - 30.67 \approx 102.7\text{ k}\Omega$$

#### Đề bài

**Bài 12.73 (Razavi, Design Problem, tr. 682 / PDF 683):** Thiết kế mạch khuếch đại chuyển trở kháng **Voltage-Shunt** của Example 12.18 (gồm tầng CG $M_1, R_{D1}$ + tầng CS $M_2, R_{D2}$ + hồi tiếp $R_F$ từ $V_{out}$ về cực S của $M_1$) đạt $R_0 = 10\text{ k}\Omega$, $R_{f,closed} = 1\text{ k}\Omega$, $Z_{if} = 50\ \Omega$, $Z_{of} = 200\ \Omega$ với $R_{D1} = 1\text{ k}\Omega$ (giả sử $R_F$ lớn, $\lambda = 0$).

> **Question #1: Thiết kế RF, RD2, gm1 và gm2**
>
> Suy ra từng tham số từ hệ số $(1 + K R_0)$.

> **Answer #1: Thiết kế RF, RD2, gm1 và gm2**
>
> - Hệ số giảm hồi tiếp: $1 + K R_0 = \frac{R_0}{R_{f,closed}} = \frac{10\text{ k}\Omega}{1\text{ k}\Omega} = 10 \Rightarrow K R_0 = 9$.
> - Vì $K = \frac{1}{R_F}$: $R_F = \frac{R_0}{9} = \frac{10\text{ k}\Omega}{9} \approx 1.11\text{ k}\Omega$. *(Lưu ý: giá trị này khá nhỏ so với $R_{D2}$ nên giả thiết "$R_F$ rất lớn" chỉ đúng gần đúng; thực tế cần xét thêm tải $R_F$.)*
> - Từ trở kháng ra: $Z_{of} = \frac{R_{D2}}{1 + K R_0} = 200\ \Omega \Rightarrow R_{D2} = 2\text{ k}\Omega$.
> - Từ độ lợi vòng hở: $R_0 = R_{D1} g_{m2} R_{D2} = 10\text{ k}\Omega \Rightarrow g_{m2} = \frac{10\text{ k}}{1\text{ k}\times 2\text{ k}} = 5\text{ mS}$.
> - Từ trở kháng vào: $Z_{if} = \frac{1/g_{m1}}{1 + K R_0} = 50\ \Omega \Rightarrow \frac{1}{g_{m1}} = 500\ \Omega \Rightarrow g_{m1} = 2\text{ mS}$.
