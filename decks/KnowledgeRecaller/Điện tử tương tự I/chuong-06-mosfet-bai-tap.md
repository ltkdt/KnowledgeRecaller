# Điện tử tương tự I

## Chương 6: Vật lý và mô hình MOSFET

*Nguồn bài tập: Fundamentals of Microelectronics – Behzad Razavi, Chapter 6 (tr. 314–317 / PDF 315–318). Quy ước mặc định: $\mu_n C_{ox} = 200\ \mu\text{A/V}^2$, $\mu_p C_{ox} = 100\ \mu\text{A/V}^2$, $V_{TH,n} = 0.4\text{ V}$, $V_{TH,p} = -0.4\text{ V}$.*

### Xác định vùng hoạt động của MOSFET

#### Đề bài

**Bài 6.19 (Razavi, Fig. 6.38, tr. 314 / PDF 315):** Xác định vùng hoạt động (Cutoff / Triode / Saturation) của transistor NMOS $M_1$ trong 9 mạch (a)–(i) ở hình vẽ. Nhắc lại: $V_{TH} = 0.4\text{ V}$, và với NMOS đối xứng nếu $V_D < V_S$ thì cực nguồn và cực máng đổi vai trò cho nhau.

<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 640 280" width="640" height="280">
  <g stroke="currentColor" fill="none" stroke-width="1.4" stroke-linecap="round" font-family="sans-serif" font-size="11">
    <text x="320" y="18" text-anchor="middle" fill="currentColor" stroke="none" font-size="13" font-weight="bold">9 cấu hình NMOS cần xác định vùng hoạt động (Fig. 6.38)</text>
    <!-- Hàng 1: (a) (b) (c) -->
    <!-- (a) G=0.5 D=2 S=0.5 -->
    <g transform="translate(80,55)">
      <line x1="0" y1="5" x2="0" y2="28"/><line x1="0" y1="15" x2="18" y2="15"/>
      <line x1="18" y1="3" x2="18" y2="27" stroke-width="2.2"/>
      <line x1="18" y1="5" x2="36" y2="5"/><line x1="18" y1="25" x2="36" y2="25"/>
      <line x1="36" y1="5" x2="36" y2="-10"/><line x1="36" y1="25" x2="36" y2="40"/>
      <text x="-4" y="19" text-anchor="end" fill="currentColor" stroke="none">G: 0.5V</text>
      <text x="42" y="-3" fill="currentColor" stroke="none">D: 2V</text>
      <text x="42" y="42" fill="currentColor" stroke="none">S: 0.5V</text>
      <text x="20" y="56" text-anchor="middle" fill="currentColor" stroke="none" font-weight="bold">(a)</text>
    </g>
    <!-- (b) G=1.5 D=2 S=0.5 -->
    <g transform="translate(290,55)">
      <line x1="0" y1="15" x2="18" y2="15"/>
      <line x1="18" y1="3" x2="18" y2="27" stroke-width="2.2"/>
      <line x1="18" y1="5" x2="36" y2="5"/><line x1="18" y1="25" x2="36" y2="25"/>
      <line x1="36" y1="5" x2="36" y2="-10"/><line x1="36" y1="25" x2="36" y2="40"/>
      <text x="-4" y="19" text-anchor="end" fill="currentColor" stroke="none">G: 1.5V</text>
      <text x="42" y="-3" fill="currentColor" stroke="none">D: 2V</text>
      <text x="42" y="42" fill="currentColor" stroke="none">S: 0.5V</text>
      <text x="20" y="56" text-anchor="middle" fill="currentColor" stroke="none" font-weight="bold">(b)</text>
    </g>
    <!-- (c) G=1.5 D=0.5 S=0.5 -->
    <g transform="translate(500,55)">
      <line x1="0" y1="15" x2="18" y2="15"/>
      <line x1="18" y1="3" x2="18" y2="27" stroke-width="2.2"/>
      <line x1="18" y1="5" x2="36" y2="5"/><line x1="18" y1="25" x2="36" y2="25"/>
      <line x1="36" y1="5" x2="36" y2="-10"/><line x1="36" y1="25" x2="36" y2="40"/>
      <text x="-4" y="19" text-anchor="end" fill="currentColor" stroke="none">G: 1.5V</text>
      <text x="42" y="-3" fill="currentColor" stroke="none">D: 0.5V</text>
      <text x="42" y="42" fill="currentColor" stroke="none">S: 0.5V</text>
      <text x="20" y="56" text-anchor="middle" fill="currentColor" stroke="none" font-weight="bold">(c)</text>
    </g>
    <!-- Hàng 2: (d) (e) (f) -->
    <g transform="translate(80,140)">
      <line x1="0" y1="15" x2="18" y2="15"/>
      <line x1="18" y1="3" x2="18" y2="27" stroke-width="2.2"/>
      <line x1="18" y1="5" x2="36" y2="5"/><line x1="18" y1="25" x2="36" y2="25"/>
      <line x1="36" y1="5" x2="36" y2="-10"/><line x1="36" y1="25" x2="36" y2="40"/>
      <text x="-4" y="19" text-anchor="end" fill="currentColor" stroke="none">G: 1.5V</text>
      <text x="42" y="-3" fill="currentColor" stroke="none">D: 0V</text>
      <text x="42" y="42" fill="currentColor" stroke="none">S: 0.5V</text>
      <text x="20" y="56" text-anchor="middle" fill="currentColor" stroke="none" font-weight="bold">(d)</text>
    </g>
    <g transform="translate(290,140)">
      <line x1="0" y1="15" x2="18" y2="15"/>
      <line x1="18" y1="3" x2="18" y2="27" stroke-width="2.2"/>
      <line x1="18" y1="5" x2="36" y2="5"/><line x1="18" y1="25" x2="36" y2="25"/>
      <line x1="36" y1="5" x2="36" y2="-10"/><line x1="36" y1="25" x2="36" y2="40"/>
      <text x="-4" y="19" text-anchor="end" fill="currentColor" stroke="none">G: 1.5V</text>
      <text x="42" y="-3" fill="currentColor" stroke="none">D: 0.5V</text>
      <text x="42" y="42" fill="currentColor" stroke="none">S: 0V</text>
      <text x="20" y="56" text-anchor="middle" fill="currentColor" stroke="none" font-weight="bold">(e)</text>
    </g>
    <g transform="translate(500,140)">
      <line x1="0" y1="15" x2="18" y2="15"/><line x1="0" y1="15" x2="0" y2="-10"/><line x1="0" y1="-10" x2="36" y2="-10"/>
      <line x1="18" y1="3" x2="18" y2="27" stroke-width="2.2"/>
      <line x1="18" y1="5" x2="36" y2="5"/><line x1="18" y1="25" x2="36" y2="25"/>
      <line x1="36" y1="5" x2="36" y2="-10"/><line x1="36" y1="25" x2="36" y2="40"/>
      <text x="42" y="-3" fill="currentColor" stroke="none">G=D: 0.5V</text>
      <text x="42" y="42" fill="currentColor" stroke="none">S: 0.5V</text>
      <text x="20" y="56" text-anchor="middle" fill="currentColor" stroke="none" font-weight="bold">(f)</text>
    </g>
    <!-- Hàng 3: (g) (h) (i) -->
    <g transform="translate(80,222)">
      <line x1="0" y1="15" x2="18" y2="15"/>
      <line x1="18" y1="3" x2="18" y2="27" stroke-width="2.2"/>
      <line x1="18" y1="5" x2="36" y2="5"/><line x1="18" y1="25" x2="36" y2="25"/>
      <line x1="36" y1="5" x2="36" y2="-10"/><line x1="36" y1="25" x2="36" y2="40"/>
      <text x="-4" y="19" text-anchor="end" fill="currentColor" stroke="none">G: 0V</text>
      <text x="42" y="-3" fill="currentColor" stroke="none">D: 0V</text>
      <text x="42" y="42" fill="currentColor" stroke="none">S: −0.5V</text>
      <text x="20" y="54" text-anchor="middle" fill="currentColor" stroke="none" font-weight="bold">(g)</text>
    </g>
    <g transform="translate(290,222)">
      <line x1="0" y1="15" x2="18" y2="15"/>
      <line x1="18" y1="3" x2="18" y2="27" stroke-width="2.2"/>
      <line x1="18" y1="5" x2="36" y2="5"/><line x1="18" y1="25" x2="36" y2="25"/>
      <line x1="36" y1="5" x2="36" y2="-10"/><line x1="36" y1="25" x2="36" y2="40"/>
      <text x="-4" y="19" text-anchor="end" fill="currentColor" stroke="none">G: 0V</text>
      <text x="42" y="-3" fill="currentColor" stroke="none">D: 0V</text>
      <text x="42" y="42" fill="currentColor" stroke="none">S: −1V</text>
      <text x="20" y="54" text-anchor="middle" fill="currentColor" stroke="none" font-weight="bold">(h)</text>
    </g>
    <g transform="translate(500,222)">
      <line x1="0" y1="15" x2="18" y2="15"/>
      <line x1="18" y1="3" x2="18" y2="27" stroke-width="2.2"/>
      <line x1="18" y1="5" x2="36" y2="5"/><line x1="18" y1="25" x2="36" y2="25"/>
      <line x1="36" y1="5" x2="36" y2="-10"/><line x1="36" y1="25" x2="36" y2="40"/>
      <text x="-4" y="19" text-anchor="end" fill="currentColor" stroke="none">G: 0V</text>
      <text x="42" y="-3" fill="currentColor" stroke="none">D: 0.5V</text>
      <text x="42" y="42" fill="currentColor" stroke="none">S: −0.5V</text>
      <text x="20" y="54" text-anchor="middle" fill="currentColor" stroke="none" font-weight="bold">(i)</text>
    </g>
  </g>
</svg>

> **Question #1: Vùng hoạt động các trường hợp (a)–(c)**
>
> Tính $V_{GS}$, $V_{GS}-V_{TH}$, $V_{DS}$ và kết luận vùng hoạt động của (a), (b), (c).

> **Answer #1: Vùng hoạt động các trường hợp (a)–(c)**
>
> - **(a)** $V_{GS} = 0.5 - 0.5 = 0\text{ V} < 0.4\text{ V} \Rightarrow$ **Cutoff (ngắt)**.
> - **(b)** $V_{GS} = 1.5 - 0.5 = 1\text{ V}$, $V_{GS} - V_{TH} = 0.6\text{ V}$, $V_{DS} = 2 - 0.5 = 1.5\text{ V} \ge 0.6\text{ V} \Rightarrow$ **Saturation (bão hòa)**.
> - **(c)** $V_{GS} = 1\text{ V}$, $V_{GS} - V_{TH} = 0.6\text{ V}$, $V_{DS} = 0.5 - 0.5 = 0\text{ V} < 0.6\text{ V} \Rightarrow$ **Deep triode (tuyến tính sâu)**.

> **Question #2: Vùng hoạt động các trường hợp (d)–(f)**
>
> Lưu ý đổi vai trò D/S ở (d). Kết luận vùng hoạt động của (d), (e), (f).

> **Answer #2: Vùng hoạt động các trường hợp (d)–(f)**
>
> - **(d)** Vì cực trên ở $0\text{ V}$ thấp hơn cực dưới $0.5\text{ V}$ nên **cực trên là Source thực, cực dưới là Drain thực**: $V_{GS,\text{thực}} = 1.5 - 0 = 1.5\text{ V}$, $V_{DS,\text{thực}} = 0.5 - 0 = 0.5\text{ V} < 1.5 - 0.4 = 1.1\text{ V} \Rightarrow$ **Triode (tuyến tính)**.
> - **(e)** $V_{GS} = 1.5\text{ V}$, $V_{GS}-V_{TH} = 1.1\text{ V}$, $V_{DS} = 0.5\text{ V} < 1.1\text{ V} \Rightarrow$ **Triode**.
> - **(f)** Mắc kiểu diode ($V_G = V_D = 0.5\text{ V}$), $V_{GS} = 0.5 - 0.5 = 0\text{ V} < 0.4\text{ V} \Rightarrow$ **Cutoff**.

> **Question #3: Vùng hoạt động các trường hợp (g)–(i)**
>
> Chú ý cực âm nguồn pin nối vào cực S trong (g), (h), (i). Kết luận vùng hoạt động.

> **Answer #3: Vùng hoạt động các trường hợp (g)–(i)**
>
> - **(g)** $V_S = -0.5\text{ V}$, $V_G = V_D = 0\text{ V} \Rightarrow V_{GS} = 0.5\text{ V}$, $V_{GS}-V_{TH} = 0.1\text{ V}$, $V_{DS} = 0.5\text{ V} \ge 0.1\text{ V} \Rightarrow$ **Saturation**.
> - **(h)** $V_S = -1\text{ V}$, $V_G = V_D = 0\text{ V} \Rightarrow V_{GS} = 1\text{ V}$, $V_{GS}-V_{TH} = 0.6\text{ V}$, $V_{DS} = 1\text{ V} \ge 0.6\text{ V} \Rightarrow$ **Saturation**.
> - **(i)** $V_S = -0.5\text{ V}$, $V_G = 0\text{ V}$, $V_D = 0.5\text{ V} \Rightarrow V_{GS} = 0.5\text{ V}$, $V_{GS}-V_{TH} = 0.1\text{ V}$, $V_{DS} = 1\text{ V} \ge 0.1\text{ V} \Rightarrow$ **Saturation**.

#### Đề bài

**Bài 6.20 (Razavi, Fig. 6.39, tr. 314 / PDF 315):** Xác định vùng hoạt động của NMOS $M_1$ trong 4 mạch (a)–(d) đặt nằm ngang như hình vẽ ($V_{TH} = 0.4\text{ V}$).

<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 560 190" width="560" height="190">
  <g stroke="currentColor" fill="none" stroke-width="1.5" stroke-linecap="round" font-family="sans-serif" font-size="11">
    <text x="280" y="18" text-anchor="middle" fill="currentColor" stroke="none" font-size="13" font-weight="bold">NMOS đặt nằm ngang (Fig. 6.39)</text>
    <!-- (a) G=0, L=0, R=1V -->
    <g transform="translate(80,55)">
      <line x1="25" y1="-15" x2="25" y2="5"/><line x1="5" y1="5" x2="45" y2="5" stroke-width="2.2"/>
      <line x1="10" y1="5" x2="10" y2="22"/><line x1="40" y1="5" x2="40" y2="22"/>
      <line x1="-12" y1="22" x2="10" y2="22"/><line x1="40" y1="22" x2="62" y2="22"/>
      <text x="25" y="-20" text-anchor="middle" fill="currentColor" stroke="none">G: 0V</text>
      <text x="-16" y="25" text-anchor="end" fill="currentColor" stroke="none">0V</text>
      <text x="66" y="25" fill="currentColor" stroke="none">1V</text>
      <text x="25" y="42" text-anchor="middle" fill="currentColor" stroke="none" font-weight="bold">(a)</text>
    </g>
    <!-- (b) G=0, L=1V, R=0 -->
    <g transform="translate(360,55)">
      <line x1="25" y1="-15" x2="25" y2="5"/><line x1="5" y1="5" x2="45" y2="5" stroke-width="2.2"/>
      <line x1="10" y1="5" x2="10" y2="22"/><line x1="40" y1="5" x2="40" y2="22"/>
      <line x1="-12" y1="22" x2="10" y2="22"/><line x1="40" y1="22" x2="62" y2="22"/>
      <text x="25" y="-20" text-anchor="middle" fill="currentColor" stroke="none">G: 0V</text>
      <text x="-16" y="25" text-anchor="end" fill="currentColor" stroke="none">1V</text>
      <text x="66" y="25" fill="currentColor" stroke="none">0V</text>
      <text x="25" y="42" text-anchor="middle" fill="currentColor" stroke="none" font-weight="bold">(b)</text>
    </g>
    <!-- (c) G=1V, L=0.2V, R=0.2V -->
    <g transform="translate(80,140)">
      <line x1="25" y1="-15" x2="25" y2="5"/><line x1="5" y1="5" x2="45" y2="5" stroke-width="2.2"/>
      <line x1="10" y1="5" x2="10" y2="22"/><line x1="40" y1="5" x2="40" y2="22"/>
      <line x1="-12" y1="22" x2="10" y2="22"/><line x1="40" y1="22" x2="62" y2="22"/>
      <text x="25" y="-20" text-anchor="middle" fill="currentColor" stroke="none">G: 1V</text>
      <text x="-16" y="25" text-anchor="end" fill="currentColor" stroke="none">0.2V</text>
      <text x="66" y="25" fill="currentColor" stroke="none">0.2V</text>
      <text x="25" y="42" text-anchor="middle" fill="currentColor" stroke="none" font-weight="bold">(c)</text>
    </g>
    <!-- (d) G=1V, L=0.2V, R=0.7V -->
    <g transform="translate(360,140)">
      <line x1="25" y1="-15" x2="25" y2="5"/><line x1="5" y1="5" x2="45" y2="5" stroke-width="2.2"/>
      <line x1="10" y1="5" x2="10" y2="22"/><line x1="40" y1="5" x2="40" y2="22"/>
      <line x1="-12" y1="22" x2="10" y2="22"/><line x1="40" y1="22" x2="62" y2="22"/>
      <text x="25" y="-20" text-anchor="middle" fill="currentColor" stroke="none">G: 1V</text>
      <text x="-16" y="25" text-anchor="end" fill="currentColor" stroke="none">0.2V</text>
      <text x="66" y="25" fill="currentColor" stroke="none">0.7V</text>
      <text x="25" y="42" text-anchor="middle" fill="currentColor" stroke="none" font-weight="bold">(d)</text>
    </g>
  </g>
</svg>

> **Question #1: Vùng hoạt động của (a)–(d) (chú ý đổi vai trò D/S)**
>
> Xác định Source thực, Drain thực và vùng hoạt động của $M_1$ trong cả 4 mạch.

> **Answer #1: Vùng hoạt động của (a)–(d) (chú ý đổi vai trò D/S)**
>
> - **(a)** Source thực = $0\text{ V}$ (trái), Drain thực = $1\text{ V}$ (phải). $V_{GS} = 0 - 0 = 0\text{ V} < 0.4\text{ V} \Rightarrow$ **Cutoff**.
> - **(b)** Source thực = $0\text{ V}$ (phải), Drain thực = $1\text{ V}$ (trái). $V_{GS} = 0 - 0 = 0\text{ V} < 0.4\text{ V} \Rightarrow$ **Cutoff**.
> - **(c)** Hai cực đều ở $0.2\text{ V}$: $V_{GS} = 1 - 0.2 = 0.8\text{ V}$, $V_{GS}-V_{TH} = 0.4\text{ V}$, $V_{DS} = 0\text{ V} < 0.4\text{ V} \Rightarrow$ **Deep triode**.
> - **(d)** Source thực = $0.2\text{ V}$ (trái), Drain thực = $0.7\text{ V}$ (phải). $V_{GS,\text{thực}} = 1 - 0.2 = 0.8\text{ V}$, $V_{GS}-V_{TH} = 0.4\text{ V}$, $V_{DS,\text{thực}} = 0.7 - 0.2 = 0.5\text{ V} \ge 0.4\text{ V} \Rightarrow$ **Saturation**.

### Hỗ dẫn $g_m$ và mô hình tín hiệu nhỏ MOSFET

#### Đề bài

**Bài 6.31 (Razavi, tr. 317 / PDF 318):** Một transistor NMOS hoạt động ở vùng bão hòa với $\lambda = 0$ cần tạo hỗ dẫn $g_m = 1/(50\ \Omega) = 20\text{ mS}$.
(a) Tìm $W/L$ nếu $I_D = 0.5\text{ mA}$.
(b) Tìm $W/L$ nếu $V_{GS} - V_{TH} = 0.5\text{ V}$.

> **Question #1: Tính W/L theo gm và ID**
>
> Dùng công thức hỗ dẫn theo dòng máng để tìm $W/L$ ở câu (a).

> **Answer #1: Tính W/L theo gm và ID**
>
> $$g_m = \sqrt{2 \mu_n C_{ox} \frac{W}{L} I_D} \Rightarrow \frac{W}{L} = \frac{g_m^2}{2 \mu_n C_{ox} I_D}$$
>
> Thay $g_m = 0.02\text{ S}$, $\mu_n C_{ox} = 200\times 10^{-6}\text{ A/V}^2$, $I_D = 0.5\times 10^{-3}\text{ A}$:
>
> $$\frac{W}{L} = \frac{(0.02)^2}{2 \times 200\times 10^{-6} \times 0.5\times 10^{-3}} = \frac{4\times 10^{-4}}{2\times 10^{-7}} = 2000$$

> **Question #2: Tính W/L theo gm và điện áp overdrive**
>
> Dùng công thức hỗ dẫn theo $V_{GS}-V_{TH}$ để tìm $W/L$ ở câu (b).

> **Answer #2: Tính W/L theo gm và điện áp overdrive**
>
> $$g_m = \mu_n C_{ox} \frac{W}{L} (V_{GS} - V_{TH}) \Rightarrow \frac{W}{L} = \frac{g_m}{\mu_n C_{ox}(V_{GS} - V_{TH})}$$
>
> $$\frac{W}{L} = \frac{0.02}{200\times 10^{-6} \times 0.5} = 200$$

#### Đề bài

**Bài 6.32 (Razavi, tr. 317 / PDF 318):** Xác định hỗ dẫn $g_m$ của MOSFET (bão hòa, $\lambda = 0$) thay đổi như thế nào trong 4 trường hợp:
(a) Tăng gấp đôi $W/L$, giữ nguyên $I_D$.
(b) Tăng gấp đôi $V_{GS}-V_{TH}$, giữ nguyên $I_D$.
(c) Tăng gấp đôi $I_D$, giữ nguyên $W/L$.
(d) Tăng gấp đôi $I_D$, giữ nguyên $V_{GS}-V_{TH}$.

> **Question #1: Chọn dạng công thức gm thích hợp cho 4 trường hợp**
>
> Nêu sự thay đổi của $g_m$ ở (a), (b), (c), (d).

> **Answer #1: Chọn dạng công thức gm thích hợp cho 4 trường hợp**
>
> Ba công thức tương đương của $g_m$ (khi $\lambda = 0$):
>
> $$g_m = \mu_n C_{ox}\frac{W}{L}(V_{GS}-V_{TH}) = \sqrt{2\mu_n C_{ox}\frac{W}{L} I_D} = \frac{2 I_D}{V_{GS}-V_{TH}}$$
>
> - **(a)** Dùng $\sqrt{2\mu_n C_{ox}(W/L)I_D}$: $W/L$ tăng $2\times$, $I_D$ không đổi $\Rightarrow g_m$ tăng $\mathbf{\sqrt{2}}$ lần.
> - **(b)** Dùng $2I_D/(V_{GS}-V_{TH})$: $V_{GS}-V_{TH}$ tăng $2\times$, $I_D$ không đổi $\Rightarrow g_m$ giảm **2 lần** (còn $g_m/2$).
> - **(c)** Dùng $\sqrt{2\mu_n C_{ox}(W/L)I_D}$: $I_D$ tăng $2\times$, $W/L$ không đổi $\Rightarrow g_m$ tăng $\mathbf{\sqrt{2}}$ lần.
> - **(d)** Dùng $2I_D/(V_{GS}-V_{TH})$: $I_D$ tăng $2\times$, $V_{GS}-V_{TH}$ không đổi $\Rightarrow g_m$ tăng **2 lần**.

#### Đề bài

**Bài 6.33 (Razavi, Fig. 6.49, tr. 317 / PDF 318):** Cho $\lambda = 0.1\text{ V}^{-1}$ và $W/L = 20/0.18$ ($\mu_n C_{ox} W/L = 22.22\text{ mA/V}^2$, $V_{TH} = 0.4\text{ V}$, $V_{DD} = 1.8\text{ V}$). Xây dựng mô hình tín hiệu nhỏ và tính $g_m$, $r_O$ cho các mạch (a)–(e) ở Fig. 6.49.

<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 600 185" width="600" height="185">
  <g stroke="currentColor" fill="none" stroke-width="1.5" stroke-linecap="round" font-family="sans-serif" font-size="11">
    <text x="300" y="18" text-anchor="middle" fill="currentColor" stroke="none" font-size="13" font-weight="bold">5 mạch NMOS cần vẽ mô hình tín hiệu nhỏ (Fig. 6.49)</text>
    <!-- (a) RD=100, VG=1V -->
    <g transform="translate(55,48)">
      <line x1="25" y1="0" x2="45" y2="0" stroke-width="2.2"/><text x="35" y="-5" text-anchor="middle" fill="currentColor" stroke="none" font-size="10">1.8V</text>
      <path d="M35,0 L35,10 L40,14 L30,20 L40,26 L30,32 L35,36 L35,50"/>
      <text x="27" y="27" text-anchor="end" fill="currentColor" stroke="none" font-size="10">100Ω</text>
      <line x1="18" y1="48" x2="18" y2="72" stroke-width="2.2"/><line x1="18" y1="50" x2="35" y2="50"/><line x1="18" y1="70" x2="35" y2="70"/>
      <line x1="35" y1="70" x2="35" y2="88"/>
      <line x1="26" y1="88" x2="44" y2="88"/><line x1="29" y1="92" x2="41" y2="92"/>
      <line x1="0" y1="60" x2="18" y2="60"/><text x="-3" y="64" text-anchor="end" fill="currentColor" stroke="none" font-size="10">1V</text>
      <text x="25" y="112" text-anchor="middle" fill="currentColor" stroke="none" font-weight="bold">(a)</text>
    </g>
    <!-- (b) diode-conn, RD=5k -->
    <g transform="translate(170,48)">
      <line x1="25" y1="0" x2="45" y2="0" stroke-width="2.2"/><text x="35" y="-5" text-anchor="middle" fill="currentColor" stroke="none" font-size="10">1.8V</text>
      <path d="M35,0 L35,10 L40,14 L30,20 L40,26 L30,32 L35,36 L35,50"/>
      <text x="27" y="27" text-anchor="end" fill="currentColor" stroke="none" font-size="10">5kΩ</text>
      <line x1="18" y1="48" x2="18" y2="72" stroke-width="2.2"/><line x1="18" y1="50" x2="35" y2="50"/><line x1="18" y1="70" x2="35" y2="70"/>
      <path d="M18,60 L7,60 L7,42 L35,42"/>
      <line x1="35" y1="70" x2="35" y2="88"/>
      <line x1="26" y1="88" x2="44" y2="88"/><line x1="29" y1="92" x2="41" y2="92"/>
      <text x="25" y="112" text-anchor="middle" fill="currentColor" stroke="none" font-weight="bold">(b)</text>
    </g>
    <!-- (c) diode-conn, I=1mA -->
    <g transform="translate(285,48)">
      <line x1="25" y1="0" x2="45" y2="0" stroke-width="2.2"/><text x="35" y="-5" text-anchor="middle" fill="currentColor" stroke="none" font-size="10">1.8V</text>
      <line x1="35" y1="0" x2="35" y2="12"/>
      <circle cx="35" cy="23" r="11"/><line x1="35" y1="16" x2="35" y2="28"/>
      <polygon points="35,31 32,25 38,25" fill="currentColor"/>
      <text x="49" y="27" fill="currentColor" stroke="none" font-size="10">1mA</text>
      <line x1="35" y1="34" x2="35" y2="50"/>
      <line x1="18" y1="48" x2="18" y2="72" stroke-width="2.2"/><line x1="18" y1="50" x2="35" y2="50"/><line x1="18" y1="70" x2="35" y2="70"/>
      <path d="M18,60 L7,60 L7,42 L35,42"/>
      <line x1="35" y1="70" x2="35" y2="88"/>
      <line x1="26" y1="88" x2="44" y2="88"/><line x1="29" y1="92" x2="41" y2="92"/>
      <text x="25" y="112" text-anchor="middle" fill="currentColor" stroke="none" font-weight="bold">(c)</text>
    </g>
    <!-- (d) diode-conn G=D=1.8V, RS=2k -->
    <g transform="translate(405,48)">
      <line x1="20" y1="0" x2="45" y2="0" stroke-width="2.2"/><text x="35" y="-5" text-anchor="middle" fill="currentColor" stroke="none" font-size="10">1.8V</text>
      <line x1="35" y1="0" x2="35" y2="22"/>
      <path d="M18,32 L7,32 L7,10 L35,10"/>
      <line x1="18" y1="20" x2="18" y2="44" stroke-width="2.2"/><line x1="18" y1="22" x2="35" y2="22"/><line x1="18" y1="42" x2="35" y2="42"/>
      <path d="M35,42 L35,50 L40,54 L30,60 L40,66 L30,72 L35,76 L35,88"/>
      <text x="45" y="67" fill="currentColor" stroke="none" font-size="10">2kΩ</text>
      <line x1="26" y1="88" x2="44" y2="88"/><line x1="29" y1="92" x2="41" y2="92"/>
      <text x="25" y="112" text-anchor="middle" fill="currentColor" stroke="none" font-weight="bold">(d)</text>
    </g>
    <!-- (e) diode-conn G=D=1.8V, I=0.5mA -->
    <g transform="translate(515,48)">
      <line x1="20" y1="0" x2="45" y2="0" stroke-width="2.2"/><text x="35" y="-5" text-anchor="middle" fill="currentColor" stroke="none" font-size="10">1.8V</text>
      <line x1="35" y1="0" x2="35" y2="22"/>
      <path d="M18,32 L7,32 L7,10 L35,10"/>
      <line x1="18" y1="20" x2="18" y2="44" stroke-width="2.2"/><line x1="18" y1="22" x2="35" y2="22"/><line x1="18" y1="42" x2="35" y2="42"/>
      <line x1="35" y1="42" x2="35" y2="50"/>
      <circle cx="35" cy="61" r="11"/><line x1="35" y1="54" x2="35" y2="66"/>
      <polygon points="35,69 32,63 38,63" fill="currentColor"/>
      <text x="49" y="65" fill="currentColor" stroke="none" font-size="10">0.5mA</text>
      <line x1="35" y1="72" x2="35" y2="88"/>
      <line x1="26" y1="88" x2="44" y2="88"/><line x1="29" y1="92" x2="41" y2="92"/>
      <text x="25" y="112" text-anchor="middle" fill="currentColor" stroke="none" font-weight="bold">(e)</text>
    </g>
  </g>
</svg>

> **Question #1: Mạch tín hiệu nhỏ của (a)**
>
> Tìm điểm làm việc DC ($I_D, V_{DS}$), vẽ mô hình tín hiệu nhỏ và tính $g_m, r_O$ cho mạch (a).

> **Answer #1: Mạch tín hiệu nhỏ của (a)**
>
> Đặt $k = \mu_n C_{ox}(W/L) = 200\times 10^{-6}\times(20/0.18) = 22.22\text{ mA/V}^2$. Với $V_{GS} = 1\text{ V}$ ($V_{GS}-V_{TH} = 0.6\text{ V}$):
>
> $$I_D = \frac{1}{2} k (0.6)^2 (1 + 0.1 V_{DS}), \quad V_{DS} = 1.8 - 100 I_D$$
>
> Giải lặp được $I_D \approx 4.54\text{ mA}$, $V_{DS} \approx 1.35\text{ V} > 0.6\text{ V}$ (bão hòa). Tham số tín hiệu nhỏ:
>
> $$g_m = \frac{2I_D}{V_{GS}-V_{TH}} \approx 15.13\text{ mS}, \quad r_O = \frac{1}{\lambda I_D} \approx 2.20\text{ k}\Omega$$
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 380 140" width="380" height="140">
>   <g stroke="currentColor" fill="none" stroke-width="1.5" font-family="sans-serif" font-size="11">
>     <text x="190" y="16" text-anchor="middle" fill="currentColor" stroke="none" font-weight="bold">Mô hình tín hiệu nhỏ mạch (a) (G, S nối đất AC)</text>
>     <!-- G -->
>     <text x="35" y="48" fill="currentColor" stroke="none">G (AC=0)</text>
>     <circle cx="90" cy="45" r="2.5" fill="currentColor"/>
>     <line x1="90" y1="45" x2="90" y2="112"/>
>     <text x="98" y="80" fill="currentColor" stroke="none">vgs=0</text>
>     <!-- D node -->
>     <line x1="165" y1="45" x2="310" y2="45"/>
>     <text x="158" y="48" text-anchor="end" fill="currentColor" stroke="none">D</text>
>     <!-- gm vgs -->
>     <line x1="185" y1="45" x2="185" y2="62"/>
>     <circle cx="185" cy="78" r="16"/>
>     <line x1="185" y1="68" x2="185" y2="85"/>
>     <polygon points="185,89 181,82 189,82" fill="currentColor"/>
>     <line x1="185" y1="94" x2="185" y2="112"/>
>     <text x="206" y="82" fill="currentColor" stroke="none">gm·vgs</text>
>     <!-- rO -->
>     <line x1="255" y1="45" x2="255" y2="57"/>
>     <path d="M255,57 L261,62 L249,69 L261,76 L249,83 L261,90 L249,97 L255,101"/>
>     <line x1="255" y1="101" x2="255" y2="112"/>
>     <text x="265" y="82" fill="currentColor" stroke="none">rO</text>
>     <!-- RD -->
>     <line x1="310" y1="45" x2="310" y2="57"/>
>     <path d="M310,57 L316,62 L304,69 L316,76 L304,83 L316,90 L304,97 L310,101"/>
>     <line x1="310" y1="101" x2="310" y2="112"/>
>     <text x="320" y="82" fill="currentColor" stroke="none">RD=100Ω</text>
>     <!-- GND -->
>     <line x1="90" y1="112" x2="310" y2="112"/>
>     <line x1="190" y1="112" x2="190" y2="124"/>
>     <line x1="178" y1="124" x2="202" y2="124"/>
>     <line x1="182" y1="129" x2="198" y2="129"/>
>   </g>
> </svg>

> **Question #2: Mạch tín hiệu nhỏ các cấu hình diode-connected (b), (c), (d), (e)**
>
> Vì sao cả 4 mạch (b)–(e) đều tương đương điện trở $\frac{1}{g_m} \parallel r_O$ (nối tiếp/song song với $R_D$ hoặc $R_S$)? Nêu giá trị $g_m, r_O$ của từng mạch.

> **Answer #2: Mạch tín hiệu nhỏ các cấu hình diode-connected (b), (c), (d), (e)**
>
> Với MOSFET nối kiểu diode ($G = D$), điện áp $v_{gs} = v_{ds}$ nên dòng nguồn $g_m v_{gs}$ tỷ lệ thuận với $v_{ds}$ và tương đương điện trở $1/g_m$ song song $r_O$. (Nguồn dòng DC lý tưởng là hở mạch trong AC.)
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 420 120" width="420" height="120">
>   <g stroke="currentColor" fill="none" stroke-width="1.5" font-family="sans-serif" font-size="11">
>     <text x="210" y="16" text-anchor="middle" fill="currentColor" stroke="none" font-weight="bold">Biến đổi tương đương MOSFET mắc diode</text>
>     <!-- (b) -->
>     <text x="70" y="34" text-anchor="middle" fill="currentColor" stroke="none">(b): (1/gm || rO || RD)</text>
>     <path d="M70,42 L70,52 L76,56 L64,62 L76,68 L64,74 L70,78 L70,92"/>
>     <line x1="58" y1="92" x2="82" y2="92"/><line x1="62" y1="97" x2="78" y2="97"/>
>     <!-- (c) -->
>     <text x="210" y="34" text-anchor="middle" fill="currentColor" stroke="none">(c): (1/gm || rO)</text>
>     <path d="M210,42 L210,52 L216,56 L204,62 L216,68 L204,74 L210,78 L210,92"/>
>     <line x1="198" y1="92" x2="222" y2="92"/><line x1="202" y1="97" x2="218" y2="97"/>
>     <!-- (d) -->
>     <text x="345" y="34" text-anchor="middle" fill="currentColor" stroke="none">(d): (1/gm || rO || RS)</text>
>     <path d="M345,42 L345,52 L351,56 L339,62 L351,68 L339,74 L345,78 L345,92"/>
>     <line x1="333" y1="92" x2="357" y2="92"/><line x1="337" y1="97" x2="353" y2="97"/>
>     <text x="210" y="112" text-anchor="middle" fill="currentColor" stroke="none" font-size="10">Mạch (e): nguồn 0.5 mA hở mạch trong AC nên giống hệt (c): R_eq = (1/gm) || rO</text>
>   </g>
> </svg>
>
> | Mạch | $I_D$ | $V_{GS}$ | $g_m$ | $r_O = 1/(\lambda I_D)$ | Trở kháng tương đương AC |
> |---|---|---|---|---|---|
> | (b) | $0.251\text{ mA}$ | $0.546\text{ V}$ | $3.43\text{ mS}$ | $39.9\text{ k}\Omega$ | $(1/g_m) \parallel r_O \parallel 5\text{ k}\Omega$ |
> | (c) | $1.000\text{ mA}$ | $0.690\text{ V}$ | $6.89\text{ mS}$ | $10.0\text{ k}\Omega$ | $(1/g_m) \parallel r_O$ |
> | (d) | $0.588\text{ mA}$ | $0.623\text{ V}$ | $5.27\text{ mS}$ | $17.0\text{ k}\Omega$ | $(1/g_m) \parallel r_O \parallel 2\text{ k}\Omega$ |
> | (e) | $0.500\text{ mA}$ | $0.606\text{ V}$ | $4.86\text{ mS}$ | $20.0\text{ k}\Omega$ | $(1/g_m) \parallel r_O$ |
>
> *(Ghi chú: nếu bỏ qua hệ số $1+\lambda V_{DS}$ lúc tính điểm tĩnh DC ở (c), được $V_{GS}=0.70\text{ V}, g_m = 6.67\text{ mS}$.)*
