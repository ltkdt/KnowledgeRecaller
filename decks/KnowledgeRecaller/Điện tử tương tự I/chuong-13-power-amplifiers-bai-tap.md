# Điện tử tương tự I

## Chương 13: Tầng công suất (Output Stages & Power Amplifiers)

*Nguồn bài tập: Fundamentals of Microelectronics – Behzad Razavi, Chapter 13 (tr. 712–717 / PDF 713–718). Quy ước mặc định: $V_{CC} = +5\text{ V}$, $V_{EE} = -5\text{ V}$, $V_{BE,on} = 0.8\text{ V}$, $V_T = 26\text{ mV}$, $I_S = 6\times 10^{-17}\text{ A}$, $V_A = \infty$, $R_L = 8\ \Omega$, $\beta \gg 1$.*

### Tầng công suất Class A (Emitter Follower)

#### Đề bài

**Bài 13.1 (Razavi, Fig. 13.30, tr. 712–713 / PDF 713–714):** Xét tầng Emitter Follower (Class A) như hình vẽ cần cấp công suất trung bình $P_L = 0.5\text{ W}$ cho tải $R_L = 8\ \Omega$.
(a) Tìm dòng tĩnh $I_1$ để độ lợi tín hiệu nhỏ đạt $A_v = 0.8$.
(b) Với $g_m = I_C / V_T$, tính lại độ lợi tín hiệu nhỏ khi $V_{in}$ đạt đỉnh dương (sự thay đổi này biểu thị độ phi tuyến).

<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 280 185" width="280" height="185">
  <g stroke="currentColor" fill="none" stroke-width="1.5" stroke-linecap="round" font-family="sans-serif" font-size="12">
    <text x="140" y="18" text-anchor="middle" fill="currentColor" stroke="none" font-weight="bold">Emitter Follower Class A (Fig. 13.30)</text>
    <line x1="120" y1="36" x2="170" y2="36" stroke-width="2.2"/><text x="177" y="40" fill="currentColor" stroke="none">VCC = +5V</text>
    <line x1="145" y1="36" x2="145" y2="62"/>
    <line x1="122" y1="54" x2="122" y2="90" stroke-width="2.2"/>
    <line x1="122" y1="68" x2="145" y2="62"/><line x1="122" y1="80" x2="145" y2="86"/>
    <polygon points="145,86 136,80 138,88" fill="currentColor"/>
    <line x1="78" y1="72" x2="122" y2="72"/><circle cx="75" cy="72" r="3"/><text x="67" y="76" text-anchor="end" fill="currentColor" stroke="none">Vin</text>
    <text x="155" y="76" fill="currentColor" stroke="none">Q1</text>
    <!-- Vout, RL, I1 -->
    <line x1="145" y1="86" x2="145" y2="112"/>
    <circle cx="145" cy="100" r="2.5" fill="currentColor"/>
    <line x1="145" y1="100" x2="215" y2="100"/><circle cx="218" cy="100" r="3"/><text x="226" y="104" fill="currentColor" stroke="none">Vout</text>
    <circle cx="185" cy="100" r="2.5" fill="currentColor"/>
    <path d="M185,100 L185,112 L191,117 L179,123 L191,129 L179,135 L185,140 L185,154"/>
    <text x="196" y="130" fill="currentColor" stroke="none">RL</text>
    <line x1="173" y1="154" x2="197" y2="154"/>
    <circle cx="145" cy="126" r="12"/><line x1="145" y1="118" x2="145" y2="132"/><polygon points="145,135 142,129 148,129" fill="currentColor"/>
    <text x="126" y="130" text-anchor="end" fill="currentColor" stroke="none">I1</text>
    <line x1="145" y1="138" x2="145" y2="162"/>
    <line x1="125" y1="162" x2="165" y2="162" stroke-width="2"/><text x="172" y="166" fill="currentColor" stroke="none">VEE = −5V</text>
  </g>
</svg>

> **Question #1: Tính I1 để đạt Av = 0.8**
>
> Viết công thức độ lợi tín hiệu nhỏ của tầng EF và tìm $I_1$.

> **Answer #1: Tính I1 để đạt Av = 0.8**
>
> $$A_v = \frac{R_L}{\frac{1}{g_m} + R_L} = 0.8 \Rightarrow \frac{1}{g_m} = \frac{R_L}{4} = \frac{8}{4} = 2\ \Omega \Rightarrow g_m = 0.5\text{ S}$$
>
> Từ $g_m = I_1 / V_T$ (với $V_T = 26\text{ mV}$):
>
> $$I_1 = g_m V_T = 0.5 \times 0.026 = 13\text{ mA}$$
>
> *(Lưu ý thực tế: $I_1 = 13\text{ mA}$ quá nhỏ so với dòng đỉnh ra tải $I_p = \sqrt{2 P_L / R_L} \approx 354\text{ mA}$ nên ở nửa chu kỳ âm $Q_1$ sẽ bị ngắt!)*

> **Question #2: Tính lại Av ở đỉnh dương**
>
> Tính biên độ đỉnh $V_p, I_p$, dòng $I_{C,\max}$ và $A_v$ tại đỉnh dương.

> **Answer #2: Tính lại Av ở đỉnh dương**
>
> Với $P_L = \frac{V_p^2}{2 R_L} = 0.5\text{ W}$ và $R_L = 8\ \Omega$:
>
> $$V_p = \sqrt{2 \times 0.5 \times 8} = 2.83\text{ V}, \quad I_p = \frac{V_p}{R_L} \approx 353.6\text{ mA}$$
>
> Tại đỉnh dương: $I_{C,\text{pk}} = I_1 + I_p = 13 + 353.6 = 366.6\text{ mA} \Rightarrow g_{m,\text{pk}} = \frac{I_{C,\text{pk}}}{V_T} \approx 14.1\text{ S}$. Do đó:
>
> $$A_{v,\text{pk}} = \frac{8}{1/14.1 + 8} \approx 0.991$$
>
> Độ lợi tăng từ $0.8$ lên $0.991$ gây méo phi tuyến đáng kể.

#### Đề bài

**Bài 13.3 (Razavi, tr. 713 / PDF 714):** Một sinh viên thiết kế tầng Emitter Follower (Fig. 13.30) đạt độ lợi tín hiệu nhỏ $A_v = 0.7$ với tải $R_L = 4\ \Omega$. Với tín hiệu vào hình sin, ước lượng công suất trung bình lớn nhất có thể cấp ra tải mà **không làm $Q_1$ ngắt**.

> **Question #1: Tìm I1 và công suất cực đại không cắt**
>
> Dùng điều kiện $I_p \le I_1$ để tính $P_{L,\max}$.

> **Answer #1: Tìm I1 và công suất cực đại không cắt**
>
> Từ $A_v = \frac{R_L}{1/g_m + R_L} = 0.7$:
>
> $$\frac{1}{g_m} = R_L \frac{0.3}{0.7} = \frac{1.2}{0.7} \approx 1.714\ \Omega \Rightarrow I_1 = \frac{V_T}{1/g_m} = \frac{0.026}{1.714} \approx 15.17\text{ mA}$$
>
> Để $Q_1$ không bị ngắt ở đáy âm, dòng đỉnh ra tải tối đa bằng $I_1$:
>
> $$P_{L,\max} = \frac{1}{2} I_1^2 R_L = \frac{1}{2}(15.17\times 10^{-3})^2 (4) \approx 0.46\text{ mW}$$

#### Đề bài

**Bài 13.50 (Razavi, Design Problem, tr. 717 / PDF 718):** Thiết kế tầng Emitter Follower (Fig. 13.30, $V_{CC}=+5\text{ V}, V_{EE}=-5\text{ V}$) lái tải $R_L = 4\ \Omega$ với độ lợi $A_v = 0.8$. Tính $I_1$, biên độ đỉnh ngõ ra tối đa không cắt và công suất định mức (power rating) tối thiểu của $Q_1$.

> **Question #1: Tính I1, VP,max và công suất định mức Q1**
>
> Nhớ công suất tiêu tán lớn nhất của $Q_1$ trong Class A là lúc **không có tín hiệu**!

> **Answer #1: Tính I1, VP,max và công suất định mức Q1**
>
> - Từ $A_v = \frac{4}{1/g_m + 4} = 0.8 \Rightarrow \frac{1}{g_m} = 1\ \Omega \Rightarrow g_m = 1\text{ S} \Rightarrow I_1 = g_m V_T = 26\text{ mA}$.
> - Biên độ đỉnh tối đa không làm $Q_1$ ngắt: $V_{p,\max} = I_1 R_L = 26\text{ mA} \times 4\ \Omega = 104\text{ mV}$.
> - Công suất tiêu tán lớn nhất trên $Q_1$ (lúc tĩnh $V_{out} = 0$, $V_{CE1} = V_{CC} = 5\text{ V}$):
>
> $$P_{Q1,\max} = V_{CC} I_1 = 5\text{ V} \times 26\text{ mA} = 130\text{ mW}$$

### Tầng Push-Pull Class B / AB và giảm méo xuyên tâm (Crossover Distortion)

#### Đề bài

**Bài 13.16 (Razavi, Fig. 13.36, tr. 715 / PDF 716):** Xét tầng push-pull có nguồn áp bias $V_B \approx V_{BE}$ (thay vì $2V_{BE}$) mắc giữa hai cực B của $Q_1$ (NPN) và $Q_2$ (PNP).
(a) Vẽ đặc tuyến vào/ra $V_{out}(V_{in})$.
(b) Vẽ dạng sóng ngõ ra khi ngõ vào là hình sin lớn.

<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 280 205" width="280" height="205">
  <g stroke="currentColor" fill="none" stroke-width="1.5" stroke-linecap="round" font-family="sans-serif" font-size="12">
    <text x="140" y="18" text-anchor="middle" fill="currentColor" stroke="none" font-weight="bold">Push-Pull với VB ≈ VBE (Fig. 13.36)</text>
    <line x1="125" y1="34" x2="170" y2="34" stroke-width="2.2"/><text x="177" y="38" fill="currentColor" stroke="none">VCC</text>
    <!-- Q1 NPN -->
    <line x1="148" y1="34" x2="148" y2="52"/>
    <line x1="126" y1="46" x2="126" y2="76" stroke-width="2.2"/>
    <line x1="126" y1="56" x2="148" y2="52"/><line x1="126" y1="68" x2="148" y2="72"/>
    <polygon points="148,72 139,66 141,74" fill="currentColor"/>
    <text x="157" y="66" fill="currentColor" stroke="none">Q1</text>
    <!-- Output + RL -->
    <line x1="148" y1="72" x2="148" y2="126"/>
    <circle cx="148" cy="100" r="2.5" fill="currentColor"/>
    <line x1="148" y1="100" x2="215" y2="100"/><circle cx="218" cy="100" r="3"/><text x="225" y="104" fill="currentColor" stroke="none">Vout</text>
    <circle cx="188" cy="100" r="2.5" fill="currentColor"/>
    <path d="M188,100 L188,112 L194,116 L182,122 L194,128 L182,134 L188,138 L188,150"/>
    <text x="199" y="128" fill="currentColor" stroke="none">RL</text>
    <line x1="176" y1="150" x2="200" y2="150"/>
    <!-- Q2 PNP -->
    <line x1="126" y1="120" x2="126" y2="150" stroke-width="2.2"/>
    <line x1="126" y1="130" x2="148" y2="126"/><line x1="126" y1="142" x2="148" y2="146"/>
    <polygon points="126,130 135,124 133,132" fill="currentColor"/>
    <text x="157" y="138" fill="currentColor" stroke="none">Q2</text>
    <line x1="148" y1="146" x2="148" y2="174"/>
    <line x1="125" y1="174" x2="170" y2="174" stroke-width="2"/><text x="177" y="178" fill="currentColor" stroke="none">VEE</text>
    <!-- VB & Vin -->
    <line x1="100" y1="62" x2="126" y2="62"/><line x1="100" y1="62" x2="100" y2="90"/>
    <circle cx="100" cy="100" r="11"/>
    <text x="100" y="98" text-anchor="middle" fill="currentColor" stroke="none" font-size="10">+</text>
    <text x="100" y="108" text-anchor="middle" fill="currentColor" stroke="none" font-size="10">−</text>
    <text x="82" y="104" text-anchor="end" fill="currentColor" stroke="none">VB</text>
    <line x1="100" y1="111" x2="100" y2="136"/><line x1="100" y1="136" x2="126" y2="136"/>
    <circle cx="100" cy="136" r="2.5" fill="currentColor"/>
    <line x1="65" y1="136" x2="100" y2="136"/><circle cx="62" cy="136" r="3"/><text x="54" y="140" text-anchor="end" fill="currentColor" stroke="none">Vin</text>
  </g>
</svg>

> **Question #1: Vẽ đặc tuyến vào/ra và vùng chết (dead zone)**
>
> So sánh bề rộng vùng chết với mạch không có $V_B$ (rộng $2V_{BE}$) và phác họa dạng sóng.

> **Answer #1: Vẽ đặc tuyến vào/ra và vùng chết (dead zone)**
>
> - $Q_1$ dẫn khi $(V_{in} + V_B) - V_{out} \ge V_{BE} \Rightarrow V_{in} \ge 0$ (vì $V_B \approx V_{BE}$).
> - $Q_2$ dẫn khi $V_{out} - V_{in} \ge |V_{BE}| \Rightarrow V_{in} \le -|V_{BE}|$.
> - **Vùng chết (dead zone):** **$-|V_{BE}| < V_{in} < 0$** (bề rộng giảm một nửa, từ $2V_{BE}$ còn $V_{BE}$, nhưng lệch về phía âm!).
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 380 140" width="380" height="140">
>   <g stroke="currentColor" fill="none" stroke-width="1.5" font-family="sans-serif" font-size="11">
>     <text x="190" y="16" text-anchor="middle" fill="currentColor" stroke="none" font-weight="bold">Đặc tuyến Vout(Vin) với VB ≈ VBE</text>
>     <!-- Trục -->
>     <line x1="45" y1="80" x2="345" y2="80"/><line x1="195" y1="130" x2="195" y2="28"/>
>     <text x="348" y="84" fill="currentColor" stroke="none">Vin</text>
>     <text x="200" y="34" fill="currentColor" stroke="none">Vout</text>
>     <!-- Đặc tuyến -->
>     <path d="M80,122 L145,80 L195,80 L255,38" stroke-width="2.3"/>
>     <text x="145" y="96" text-anchor="middle" fill="currentColor" stroke="none">−VBE</text>
>     <text x="205" y="96" fill="currentColor" stroke="none">0</text>
>     <text x="272" y="54" fill="currentColor" stroke="none">Q1 dẫn (≈Vin)</text>
>     <text x="80" y="108" fill="currentColor" stroke="none">Q2 dẫn</text>
>     <text x="170" y="70" text-anchor="middle" fill="currentColor" stroke="none" font-size="10">Dead zone</text>
>   </g>
> </svg>
>
> Trên dạng sóng hình sin ngõ ra, phần nửa dương vẫn giữ đầy đủ nhưng khoảng giữa từ $0$ đến $-V_{BE}$ bị xén phẳng (vẫn còn méo xuyên tâm nhẹ).

#### Đề bài

**Bài 13.22 & 13.23 (Razavi, Fig. 13.11b, tr. 693 & 715 / PDF 694 & 716):** Mạch push-pull Class AB dùng 2 diode $D_1, D_2$ phân cực bằng nguồn dòng $I_1$ để triệt vùng chết.
- **Bài 13.22:** Cho $I_1 = 1\text{ mA}$ và $I_{S,Q1} = I_{S,Q2} = 16 I_{S,D1} = 16 I_{S,D2}$. Tính dòng tĩnh $I_{C1}, I_{C2}$ (khi $V_{out} = 0$, bỏ qua $I_B$).
- **Bài 13.23:** Muốn $I_{C1} = I_{C2} = 5\text{ mA}$ với $I_{S,Q1} = I_{S,Q2} = 8 I_{S,D1} = 8 I_{S,D2}$, tìm $I_1$.

> **Question #1: Tính dòng tĩnh Class AB (13.22) và dòng nguồn I1 (13.23)**
>
> Xuất phát từ vòng áp $V_{BE1} + |V_{BE2}| = V_{D1} + V_{D2}$ để giải cả hai bài.

> **Answer #1: Tính dòng tĩnh Class AB (13.22) và dòng nguồn I1 (13.23)**
>
> Từ $V_{BE1} + |V_{BE2}| = V_{D1} + V_{D2}$:
>
> $$V_T \ln\frac{I_{C1}}{I_{S,Q1}} + V_T \ln\frac{I_{C2}}{I_{S,Q2}} = V_T \ln\frac{I_{D1}}{I_{S,D1}} + V_T \ln\frac{I_{D2}}{I_{S,D2}}$$
>
> Vì $I_{C1} = I_{C2} = I_C$ (tại $V_{out}=0$), $I_{D1} = I_{D2} \approx I_1$, và giả sử $I_{S,Q} = n\,I_{S,D}$:
>
> $$\frac{I_C^2}{n^2 I_{S,D}^2} = \frac{I_1^2}{I_{S,D}^2} \Rightarrow I_C = n I_1$$
>
> - **Bài 13.22** ($n = 16, I_1 = 1\text{ mA}$): **$I_{C1} = I_{C2} = 16\text{ mA}$**.
> - **Bài 13.23** ($n = 8, I_C = 5\text{ mA}$): **$I_1 = \frac{5\text{ mA}}{8} = 0.625\text{ mA}$**.

#### Đề bài

**Bài 13.26 & 13.28 (Razavi, Fig. 13.38, tr. 716 / PDF 717):** Tầng push-pull Class AB có $I_1$ lý tưởng, 2 diode $D_1, D_2$ (bỏ qua điện trở động $r_D$ của diode).
- **Bài 13.26:** Tìm biểu thức độ lợi tín hiệu nhỏ $A_v = v_{out}/v_{in}$.
- **Bài 13.28:** Tìm dòng tĩnh $I_{C1} = I_{C2}$ để đạt $A_v = 0.8$ ($R_L = 8\ \Omega$).

> **Question #1: Chứng minh Av của tầng Class AB và tính dòng tĩnh**
>
> Chú ý hai transistor $Q_1, Q_2$ tác động **song song** trong chế độ tín hiệu nhỏ!

> **Answer #1: Chứng minh Av của tầng Class AB và tính dòng tĩnh**
>
> Vì $r_D \approx 0$, dao động tín hiệu $v_{in}$ xuất hiện giống hệt nhau tại cực B của cả $Q_1$ và $Q_2$. Hai dòng biến thiên cộng lại vào $R_L$: $i_{out} = (g_{m1} + g_{m2})(v_{in} - v_{out}) = v_{out}/R_L$:
>
> $$A_v = \frac{v_{out}}{v_{in}} = \frac{(g_{m1} + g_{m2}) R_L}{1 + (g_{m1} + g_{m2}) R_L} = \frac{R_L}{\frac{1}{g_{m1} + g_{m2}} + R_L}$$
>
> - **Bài 13.28** ($A_v = 0.8$, $R_L = 8\ \Omega$, $g_{m1} = g_{m2} = g_m$):
>
> $$\frac{1}{2g_m} = \frac{R_L}{4} = 2\ \Omega \Rightarrow g_m = 0.25\text{ S} \Rightarrow I_{C1} = I_{C2} = g_m V_T = 0.25 \times 0.026 = 6.5\text{ mA}$$

### Tản nhiệt, công suất định mức và hiệu suất

#### Đề bài

**Bài 13.37 & 13.38 (Razavi, Fig. 13.15, tr. 717 / PDF 718):** Tầng push-pull Class B/AB làm việc với $V_{CC} = 5\text{ V}$, tải $R_L = 8\ \Omega$.
- **Bài 13.37:** Khi cấp công suất trung bình $P_L = 0.5\text{ W}$ ra tải, tính công suất tiêu tán trung bình trên $Q_1$.
- **Bài 13.38:** Nếu mỗi transistor có công suất định mức cực đại $P_{\max} = 0.75\text{ W}$, hỏi công suất lớn nhất mạch cấp được ra tải $8\ \Omega$ là bao nhiêu?

> **Question #1: Bài 13.37 – Công suất tiêu tán trung bình trên Q1**
>
> Áp dụng công thức $P_{av,Q1}$ của tầng push-pull.

> **Answer #1: Bài 13.37 – Công suất tiêu tán trung bình trên Q1**
>
> Biên độ đỉnh ra tải: $V_P = \sqrt{2 P_L R_L} = \sqrt{2 \times 0.5 \times 8} \approx 2.828\text{ V}$.
>
> Công suất tiêu tán trung bình trên mỗi transistor ($Q_1$ dẫn nửa chu kỳ):
>
> $$P_{av,Q1} = \frac{V_P}{\pi R_L}\left(V_{CC} - \frac{\pi V_P}{4}\right)$$
>
> $$P_{av,Q1} = \frac{2.828}{\pi \times 8}\left(5 - \frac{\pi \times 2.828}{4}\right) \approx 0.1125 \times 2.779 \approx 0.313\text{ W} = 312.7\text{ mW}$$

> **Question #2: Bài 13.38 – Công suất ra tải cực đại (bẫy thường gặp!)**
>
> Kiểm tra $P_{av,\max}$ của $Q_1$ so với định mức $0.75\text{ W}$ trước khi kết luận!

> **Answer #2: Bài 13.38 – Công suất ra tải cực đại (bẫy thường gặp!)**
>
> Công suất tiêu tán trên $Q_1$ đạt cực đại khi $V_P = \frac{2 V_{CC}}{\pi} \approx 3.18\text{ V}$:
>
> $$P_{av,Q1,\max} = \frac{V_{CC}^2}{\pi^2 R_L} = \frac{25}{\pi^2 \times 8} \approx 0.317\text{ W} < 0.75\text{ W}$$
>
> Vậy $Q_1$ **không bao giờ** chạm ngưỡng $0.75\text{ W}$! Giới hạn lúc này nằm ở **điện áp nguồn $V_{CC} = 5\text{ V}$**:
> - Lý tưởng ($V_P = V_{CC} = 5\text{ V}$): $P_{L,\max} = \frac{V_{CC}^2}{2 R_L} = \frac{25}{16} \approx 1.56\text{ W}$.
> - Kể đến $V_{BE} = 0.8\text{ V}$ ($V_P = 4.2\text{ V}$): $P_{L,\max} = \frac{4.2^2}{16} \approx 1.10\text{ W}$.

#### Đề bài

**Bài 13.44, 13.45, 13.46 & 13.48 (Razavi, tr. 717 / PDF 718):** So sánh hiệu suất $\eta = P_L / P_{\text{supply}}$ của Class A (Emitter Follower) và Class B/AB (Push-Pull):
- **13.44:** Emitter Follower, $V_P = 0.5\text{ V}$, $R_L = 8\ \Omega$, $V_{CC} = +2\text{ V}$, $V_{EE} = -2\text{ V}$, $I_1 = 70\text{ mA}$.
- **13.45 & 13.46:** Biểu thức hiệu suất khi biên độ đỉnh thực tế chỉ đạt $V_P = V_{CC} - V_{BE}$ cho EF (Class A) và Push-Pull (Class B).
- **13.48:** Push-Pull, $V_{CC} = 3\text{ V}$, cấp $P_L = 0.2\text{ W}$ cho tải $R_L = 8\ \Omega$.

> **Question #1: Hiệu suất Class A (13.44 & 13.45)**
>
> Tính $\eta$ ở bài 13.44 và viết công thức tổng quát ở 13.45.

> **Answer #1: Hiệu suất Class A (13.44 & 13.45)**
>
> Với nguồn đối xứng $\pm V_{CC}$, $P_L = \frac{V_P^2}{2 R_L}$ và $P_{\text{supply}} = 2 V_{CC} I_1$:
> - **Bài 13.44:**
>
> $$P_L = \frac{0.5^2}{16} = 15.625\text{ mW}, \quad P_{\text{supply}} = 2(2)(70\text{ mA}) = 280\text{ mW}$$
>
> $$\eta = \frac{15.625}{280} \times 100\% \approx 5.58\%$$
>
> - **Bài 13.45:** Với $I_1 = V_P / R_L$ và $V_P = V_{CC} - V_{BE}$:
>
> $$\eta = \frac{1}{4}\cdot\frac{V_P}{V_{CC}} = \frac{1}{4}\left(1 - \frac{V_{BE}}{V_{CC}}\right)$$

> **Question #2: Hiệu suất Class B Push-Pull (13.46 & 13.48)**
>
> Viết công thức tổng quát (13.46) và tính số (13.48).

> **Answer #2: Hiệu suất Class B Push-Pull (13.46 & 13.48)**
>
> Công thức hiệu suất tầng Push-Pull: $\eta = \frac{\pi}{4}\cdot\frac{V_P}{V_{CC}}$ (cực đại $78.5\%$ khi $V_P = V_{CC}$).
>
> - **Bài 13.46:** Với $V_P = V_{CC} - V_{BE}$:
>
> $$\eta = \frac{\pi}{4}\left(1 - \frac{V_{BE}}{V_{CC}}\right)$$
>
> - **Bài 13.48:** $V_P = \sqrt{2 P_L R_L} = \sqrt{2\times 0.2\times 8} \approx 1.789\text{ V}$:
>
> $$\eta = \frac{\pi}{4}\times\frac{1.789}{3}\times 100\% \approx 46.8\%$$

#### Đề bài

**Bài 13.52 (Razavi, Design Problem, Fig. 13.38, tr. 717 / PDF 718):** Tầng push-pull Class AB dùng 2 diode bias (Fig. 13.38) phải cấp công suất $P_L = 1\text{ W}$ cho tải $R_L = 8\ \Omega$. Cho $|V_{BE}| \approx 0.8\text{ V}$ và $\beta_1 = 40$. Tìm điện áp nguồn tối thiểu $V_{CC,\min}$ và dòng nguồn $I_{1,\min}$.

> **Question #1: Tính VCC,min và I1,min**
>
> Nhớ nguồn dòng $I_1$ phải cấp đủ dòng base cho $Q_1$ khi $Q_1$ dẫn dòng đỉnh $I_P$!

> **Answer #1: Tính VCC,min và I1,min**
>
> - Biên độ đỉnh và dòng đỉnh trên tải:
>
> $$V_P = \sqrt{2 P_L R_L} = \sqrt{2 \times 1 \times 8} = 4\text{ V}, \quad I_P = \frac{V_P}{R_L} = \frac{4}{8} = 0.5\text{ A}$$
>
> - Điện áp nguồn tối thiểu (giả sử nguồn dòng $I_1$ cần tối thiểu $0\text{ V}$ headroom):
>
> $$V_{CC,\min} = V_P + V_{BE} = 4 + 0.8 = 4.8\text{ V}$$
>
> - Dòng nguồn $I_1$ tối thiểu để cấp dòng base đỉnh cho $Q_1$:
>
> $$I_{1,\min} = I_{B1,\max} = \frac{I_P}{\beta_1} = \frac{0.5}{40} = 12.5\text{ mA}$$
