# Điện tử tương tự I

## Mạch khuếch đại

### Công thức tổng quát

#### Đề bài 1: Mạch khuếch đại E chung (Common Emitter - CE)

Trình bày công thức tính các tham số xoay chiều ($R_{in}$, $R_{out}$, $A_v$, $A_i$) của mạch khuếch đại **E chung (CE)** dựa trên mô hình tín hiệu nhỏ (mô hình $\pi$). Khảo sát lần lượt theo lộ trình từ cơ bản đến mở rộng:
1. Trường hợp lý tưởng cơ bản: Không có $R_B$, không có $R_E$, bỏ qua hiệu ứng Early ($r_o = \infty$).
2. Thêm hiệu ứng Early ($r_o$ hữu hạn, vẫn không có $R_B, R_E$).
3. Thêm điện trở hồi tiếp cực phát $R_E$ (bỏ qua $r_o$ và $R_B$).
4. Thêm điện trở cực gốc $R_B$ (bỏ qua $r_o$ và $R_E$, hoặc tổng quát cả $R_B, R_E$ khi $r_o = \infty$).

**Ký hiệu quy ước:** $g_m = \frac{I_C}{V_T}$, $r_\pi = \frac{\beta}{g_m}$, $i_e = (\beta+1)i_b$, $R'_C = R_C \parallel R_L$ (nếu không nối tải $R_L$ thì $R'_C = R_C$).

<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 680 280" width="680" height="280">
  <rect width="680" height="280" fill="#1e1e1e" rx="8"/>
  <text x="150" y="30" fill="#e0e0e0" font-family="sans-serif" font-size="15" font-weight="bold" text-anchor="middle">Mạch thực tế (CE cơ bản)</text>
  <text x="490" y="30" fill="#e0e0e0" font-family="sans-serif" font-size="15" font-weight="bold" text-anchor="middle">Mạch tương đương tín hiệu nhỏ</text>
  <line x1="330" y1="25" x2="330" y2="260" stroke="#666" stroke-width="1.5" stroke-dasharray="4,4"/>
  <!-- Mạch thực tế -->
  <line x1="155" y1="50" x2="185" y2="50" stroke="#fff" stroke-width="2.5"/>
  <text x="193" y="55" fill="#aaa" font-family="sans-serif" font-size="13">VCC</text>
  <line x1="170" y1="50" x2="170" y2="70" stroke="#fff" stroke-width="1.5"/>
  <rect x="162" y="70" width="16" height="40" fill="#2d2d2d" stroke="#fff" stroke-width="1.5" rx="2"/>
  <text x="186" y="95" fill="#fff" font-family="sans-serif" font-size="13">RC</text>
  <line x1="170" y1="110" x2="170" y2="145" stroke="#fff" stroke-width="1.5"/>
  <circle cx="170" cy="128" r="2.5" fill="#fff"/>
  <line x1="170" y1="128" x2="230" y2="128" stroke="#fff" stroke-width="1.5"/>
  <circle cx="233" cy="128" r="3" fill="#1e1e1e" stroke="#fff" stroke-width="1.5"/>
  <text x="242" y="132" fill="#fff" font-family="sans-serif" font-size="13">vout</text>
  <!-- BJT Q1 -->
  <line x1="145" y1="140" x2="145" y2="185" stroke="#fff" stroke-width="2.5"/>
  <line x1="145" y1="152" x2="170" y2="145" stroke="#fff" stroke-width="1.5"/>
  <line x1="145" y1="173" x2="170" y2="180" stroke="#fff" stroke-width="1.5"/>
  <polygon points="170,180 160,173 163,182" fill="#fff"/>
  <text x="182" y="168" fill="#fff" font-family="sans-serif" font-size="13">Q1</text>
  <!-- Emitter to GND -->
  <line x1="170" y1="180" x2="170" y2="215" stroke="#fff" stroke-width="1.5"/>
  <line x1="158" y1="215" x2="182" y2="215" stroke="#fff" stroke-width="1.5"/>
  <line x1="162" y1="220" x2="178" y2="220" stroke="#fff" stroke-width="1.5"/>
  <line x1="166" y1="225" x2="174" y2="225" stroke="#fff" stroke-width="1.5"/>
  <!-- Base to vin -->
  <line x1="95" y1="162" x2="145" y2="162" stroke="#fff" stroke-width="1.5"/>
  <circle cx="95" cy="182" r="14" fill="#1e1e1e" stroke="#fff" stroke-width="1.5"/>
  <text x="95" y="180" fill="#fff" font-family="sans-serif" font-size="12" text-anchor="middle">+</text>
  <text x="95" y="191" fill="#fff" font-family="sans-serif" font-size="12" text-anchor="middle">−</text>
  <text x="65" y="186" fill="#aaa" font-family="sans-serif" font-size="13">vin</text>
  <line x1="95" y1="162" x2="95" y2="168" stroke="#fff" stroke-width="1.5"/>
  <line x1="95" y1="196" x2="95" y2="215" stroke="#fff" stroke-width="1.5"/>
  <line x1="83" y1="215" x2="107" y2="215" stroke="#fff" stroke-width="1.5"/>
  <line x1="87" y1="220" x2="103" y2="220" stroke="#fff" stroke-width="1.5"/>
  <line x1="91" y1="225" x2="99" y2="225" stroke="#fff" stroke-width="1.5"/>
  <!-- Mạch tương đương nhỏ -->
  <circle cx="380" cy="160" r="14" fill="#1e1e1e" stroke="#fff" stroke-width="1.5"/>
  <text x="380" y="158" fill="#fff" font-family="sans-serif" font-size="12" text-anchor="middle">+</text>
  <text x="380" y="169" fill="#fff" font-family="sans-serif" font-size="12" text-anchor="middle">−</text>
  <text x="352" y="164" fill="#aaa" font-family="sans-serif" font-size="13">vin</text>
  <line x1="380" y1="146" x2="380" y2="105" stroke="#fff" stroke-width="1.5"/>
  <line x1="380" y1="105" x2="435" y2="105" stroke="#fff" stroke-width="1.5"/>
  <text x="405" y="96" fill="#aaa" font-family="sans-serif" font-size="12">ib →</text>
  <!-- r_pi -->
  <rect x="427" y="125" width="16" height="45" fill="#2d2d2d" stroke="#fff" stroke-width="1.5" rx="2"/>
  <line x1="435" y1="105" x2="435" y2="125" stroke="#fff" stroke-width="1.5"/>
  <line x1="435" y1="170" x2="435" y2="215" stroke="#fff" stroke-width="1.5"/>
  <text x="410" y="152" fill="#fff" font-family="sans-serif" font-size="13">rπ</text>
  <text x="450" y="132" fill="#aaa" font-family="sans-serif" font-size="12">+</text>
  <text x="450" y="152" fill="#aaa" font-family="sans-serif" font-size="12">vπ</text>
  <text x="450" y="172" fill="#aaa" font-family="sans-serif" font-size="12">−</text>
  <!-- Nguồn dòng gm*vpi -->
  <line x1="525" y1="105" x2="525" y2="132" stroke="#fff" stroke-width="1.5"/>
  <circle cx="525" cy="148" r="16" fill="#1e1e1e" stroke="#fff" stroke-width="1.5"/>
  <line x1="525" y1="138" x2="525" y2="156" stroke="#fff" stroke-width="1.5"/>
  <polygon points="525,159 521,152 529,152" fill="#fff"/>
  <text x="546" y="152" fill="#fff" font-family="sans-serif" font-size="12">gm·vπ</text>
  <text x="510" y="120" fill="#aaa" font-family="sans-serif" font-size="12">ic ↓</text>
  <line x1="525" y1="164" x2="525" y2="215" stroke="#fff" stroke-width="1.5"/>
  <!-- RC -->
  <line x1="525" y1="105" x2="625" y2="105" stroke="#fff" stroke-width="1.5"/>
  <circle cx="525" cy="105" r="2.5" fill="#fff"/>
  <circle cx="595" cy="105" r="2.5" fill="#fff"/>
  <rect x="587" y="125" width="16" height="45" fill="#2d2d2d" stroke="#fff" stroke-width="1.5" rx="2"/>
  <line x1="595" y1="105" x2="595" y2="125" stroke="#fff" stroke-width="1.5"/>
  <line x1="595" y1="170" x2="595" y2="215" stroke="#fff" stroke-width="1.5"/>
  <text x="610" y="152" fill="#fff" font-family="sans-serif" font-size="13">RC</text>
  <circle cx="628" cy="105" r="3" fill="#1e1e1e" stroke="#fff" stroke-width="1.5"/>
  <text x="636" y="109" fill="#fff" font-family="sans-serif" font-size="13">vout</text>
  <!-- Đường đất chung -->
  <line x1="380" y1="174" x2="380" y2="215" stroke="#fff" stroke-width="1.5"/>
  <line x1="380" y1="215" x2="595" y2="215" stroke="#fff" stroke-width="1.5"/>
  <circle cx="485" cy="215" r="2.5" fill="#fff"/>
  <line x1="485" y1="215" x2="485" y2="232" stroke="#fff" stroke-width="1.5"/>
  <line x1="473" y1="232" x2="497" y2="232" stroke="#fff" stroke-width="1.5"/>
  <line x1="477" y1="237" x2="493" y2="237" stroke="#fff" stroke-width="1.5"/>
  <line x1="481" y1="242" x2="489" y2="242" stroke="#fff" stroke-width="1.5"/>
</svg>

> **Question #1: E chung — Trường hợp cơ bản (Không $R_B$, không $R_E$, $r_o = \infty$)**
>
> Viết công thức tính $R_{in}$, $R_{out}$, $A_v$ và $A_i$ cho mạch khuếch đại E chung khi không có $R_B$, không có $R_E$ và bỏ qua hiệu ứng Early ($r_o = \infty$).

> **Answer #1: E chung — Trường hợp cơ bản (Không $R_B$, không $R_E$, $r_o = \infty$)**
>
> Dòng vào đi thẳng từ chân B qua $r_\pi$ xuống đất AC; dòng ra $i_c = \beta i_b = g_m v_\pi$ đi từ đất qua tải $R'_C$ lên chân C (ngược chiều $v_{out}$):
>
> - **Trở kháng vào:**
>   $$R_{in} = r_\pi$$
> - **Trở kháng ra:**
>   $$R_{out} = R_C$$
> - **Hệ số khuếch đại dòng điện (không tải $R_L$):**
>   $$A_i = \frac{i_{out}}{i_{in}} = -\beta \quad (\text{hoặc độ lớn } |A_i| = \beta)$$
> - **Hệ số khuếch đại điện áp:**
>   $$A_v = -g_m R'_C = -\frac{\beta R'_C}{r_\pi}$$

> **Question #2: E chung — Thêm hiệu ứng Early ($r_o$ hữu hạn, không $R_B$, không $R_E$)**
>
> Khi xét thêm điện trở Early $r_o$ nối giữa cực C và cực E (lúc này E nối đất AC), các tham số $R_{in}$, $R_{out}$, $A_v$ và $A_i$ của mạch E chung cơ bản thay đổi như thế nào?

> **Answer #2: E chung — Thêm hiệu ứng Early ($r_o$ hữu hạn, không $R_B$, không $R_E$)**
>
> Vì cực E nối đất AC nên $r_o$ mắc song song trực tiếp với $R'_C$ ở ngõ ra và không tạo phản hồi về ngõ vào:
>
> - **Trở kháng vào:** Không đổi
>   $$R_{in} = r_\pi$$
> - **Trở kháng ra:**
>   $$R_{out} = R_C \parallel r_o$$
> - **Hệ số khuếch đại điện áp:**
>   $$A_v = -g_m (R'_C \parallel r_o)$$
> - **Hệ số khuếch đại dòng điện:** Chia dòng giữa $r_o$ và $R'_C$
>   $$A_i = -\beta \cdot \frac{r_o}{r_o + R'_C}$$

> **Question #3: E chung — Thêm điện trở $R_E$ (Không $R_B$, $r_o = \infty$)**
>
> Khi mắc thêm điện trở $R_E$ từ chân emitter xuống đất AC (hồi tiếp âm dòng điện - điện áp, bỏ qua $R_B$ và $r_o$), công thức tính $R_{in}$, $R_{out}$, $A_v$ và $A_i$ là gì?

> **Answer #3: E chung — Thêm điện trở $R_E$ (Không $R_B$, $r_o = \infty$)**
>
> Áp dụng quy tắc phản chiếu từ cực emitter lên cực base ($i_e = (\beta+1)i_b$), điện trở $R_E$ nhìn từ chân B bị nhân thêm $(\beta+1)$:
>
> - **Trở kháng vào:**
>   $$R_{in} = r_\pi + (\beta + 1)R_E$$
> - **Trở kháng ra:** (Vì nguồn dòng $g_m v_\pi$ hở mạch khi $v_{in} = 0 \Rightarrow v_\pi = 0$)
>   $$R_{out} = R_C$$
> - **Hệ số khuếch đại dòng điện:**
>   $$A_i = -\beta$$
> - **Hệ số khuếch đại điện áp:**
>   $$A_v = -\frac{\beta R'_C}{r_\pi + (\beta + 1)R_E} = -\frac{R'_C}{\frac{1}{g_m} + R_E}$$

> **Question #4: E chung — Thêm điện trở $R_B$ (Và dạng tổng quát có cả $R_B, R_E$, $r_o = \infty$)**
>
> Khi có thêm điện trở nối tiếp $R_B$ ở chân base (gồm điện trở định thiên/nội trở nguồn), công thức tính $R_{in}$ (từ nguồn), $R_{out}$, $A_v$ và $A_i$ trong trường hợp chỉ có $R_B$ ($R_E = 0$) và trường hợp tổng quát ($R_B \neq 0, R_E \neq 0$) là gì?

> **Answer #4: E chung — Thêm điện trở $R_B$ (Và dạng tổng quát có cả $R_B, R_E$, $r_o = \infty$)**
>
> Điện trở $R_B$ mắc nối tiếp ngay đầu vào nên cộng thẳng vào $R_{in}$ tính từ nguồn tín hiệu $v_{in}$ và không ảnh hưởng tới ngõ ra khi $r_o = \infty$:
>
> | Tham số | Chỉ có $R_B$ ($R_E = 0, r_o = \infty$) | Tổng quát có cả $R_B$ và $R_E$ ($r_o = \infty$) |
> |---|---|---|
> | **$R_{in}$ (từ nguồn)** | $R_B + r_\pi$ | $R_B + r_\pi + (\beta + 1)R_E$ |
> | **$R_{out}$** | $R_C$ | $R_C$ |
> | **$A_i$** | $-\beta$ | $-\beta$ |
> | **$A_v$ (chính xác)** | $-\dfrac{\beta R'_C}{R_B + r_\pi}$ | $-\dfrac{\beta R'_C}{R_B + r_\pi + (\beta + 1)R_E}$ |
> | **$A_v$ (dạng $1/g_m$)** | $-\dfrac{R'_C}{\frac{1}{g_m} + \frac{R_B}{\beta + 1}}$ | $-\dfrac{R'_C}{\frac{1}{g_m} + R_E + \frac{R_B}{\beta + 1}}$ |

---

#### Đề bài 2: Mạch khuếch đại B chung (Common Base - CB)

Trình bày công thức tính các tham số xoay chiều ($R_{in}$, $R_{out}$, $A_v$, $A_i$) của mạch khuếch đại **B chung (CB)** dựa trên mô hình tín hiệu nhỏ. Khảo sát lần lượt:
1. Trường hợp lý tưởng cơ bản: Không có $R_B$, không có $R_E$, bỏ qua hiệu ứng Early ($r_o = \infty$).
2. Thêm hiệu ứng Early ($r_o$ hữu hạn, không $R_B, R_E$).
3. Thêm điện trở $R_E$ mắc nối tiếp giữa nguồn $v_{in}$ và cực emitter (bỏ qua $r_o$ và $R_B$).
4. Thêm điện trở $R_B$ nối giữa cực base và đất AC (bỏ qua $r_o$, xét riêng $R_B$ và tổng quát cả $R_B, R_E$).

**Ký hiệu quy ước:** $\alpha = \frac{\beta}{\beta+1}$, $i_c = \alpha i_e$, $R'_C = R_C \parallel R_L$.

<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 680 280" width="680" height="280">
  <rect width="680" height="280" fill="#1e1e1e" rx="8"/>
  <text x="155" y="30" fill="#e0e0e0" font-family="sans-serif" font-size="15" font-weight="bold" text-anchor="middle">Mạch thực tế (CB cơ bản)</text>
  <text x="495" y="30" fill="#e0e0e0" font-family="sans-serif" font-size="15" font-weight="bold" text-anchor="middle">Mạch tương đương tín hiệu nhỏ</text>
  <line x1="330" y1="25" x2="330" y2="260" stroke="#666" stroke-width="1.5" stroke-dasharray="4,4"/>
  <!-- Mạch thực tế -->
  <line x1="155" y1="50" x2="185" y2="50" stroke="#fff" stroke-width="2.5"/>
  <text x="193" y="55" fill="#aaa" font-family="sans-serif" font-size="13">VCC</text>
  <line x1="170" y1="50" x2="170" y2="70" stroke="#fff" stroke-width="1.5"/>
  <rect x="162" y="70" width="16" height="40" fill="#2d2d2d" stroke="#fff" stroke-width="1.5" rx="2"/>
  <text x="186" y="95" fill="#fff" font-family="sans-serif" font-size="13">RC</text>
  <line x1="170" y1="110" x2="170" y2="145" stroke="#fff" stroke-width="1.5"/>
  <circle cx="170" cy="128" r="2.5" fill="#fff"/>
  <line x1="170" y1="128" x2="230" y2="128" stroke="#fff" stroke-width="1.5"/>
  <circle cx="233" cy="128" r="3" fill="#1e1e1e" stroke="#fff" stroke-width="1.5"/>
  <text x="242" y="132" fill="#fff" font-family="sans-serif" font-size="13">vout</text>
  <!-- BJT Q1 -->
  <line x1="145" y1="140" x2="145" y2="185" stroke="#fff" stroke-width="2.5"/>
  <line x1="145" y1="152" x2="170" y2="145" stroke="#fff" stroke-width="1.5"/>
  <line x1="145" y1="173" x2="170" y2="180" stroke="#fff" stroke-width="1.5"/>
  <polygon points="170,180 160,173 163,182" fill="#fff"/>
  <text x="182" y="168" fill="#fff" font-family="sans-serif" font-size="13">Q1</text>
  <!-- Base nối đất -->
  <line x1="105" y1="162" x2="145" y2="162" stroke="#fff" stroke-width="1.5"/>
  <line x1="105" y1="162" x2="105" y2="195" stroke="#fff" stroke-width="1.5"/>
  <line x1="93" y1="195" x2="117" y2="195" stroke="#fff" stroke-width="1.5"/>
  <line x1="97" y1="200" x2="113" y2="200" stroke="#fff" stroke-width="1.5"/>
  <line x1="101" y1="205" x2="109" y2="205" stroke="#fff" stroke-width="1.5"/>
  <!-- Emitter nối vin -->
  <line x1="170" y1="180" x2="170" y2="196" stroke="#fff" stroke-width="1.5"/>
  <circle cx="170" cy="210" r="14" fill="#1e1e1e" stroke="#fff" stroke-width="1.5"/>
  <text x="170" y="208" fill="#fff" font-family="sans-serif" font-size="12" text-anchor="middle">+</text>
  <text x="170" y="219" fill="#fff" font-family="sans-serif" font-size="12" text-anchor="middle">−</text>
  <text x="190" y="214" fill="#aaa" font-family="sans-serif" font-size="13">vin</text>
  <line x1="170" y1="224" x2="170" y2="240" stroke="#fff" stroke-width="1.5"/>
  <line x1="158" y1="240" x2="182" y2="240" stroke="#fff" stroke-width="1.5"/>
  <line x1="162" y1="245" x2="178" y2="245" stroke="#fff" stroke-width="1.5"/>
  <line x1="166" y1="250" x2="174" y2="250" stroke="#fff" stroke-width="1.5"/>
  <!-- Mạch tương đương nhỏ -->
  <line x1="398" y1="75" x2="422" y2="75" stroke="#fff" stroke-width="1.5"/>
  <line x1="402" y1="70" x2="418" y2="70" stroke="#fff" stroke-width="1.5"/>
  <line x1="406" y1="65" x2="414" y2="65" stroke="#fff" stroke-width="1.5"/>
  <line x1="410" y1="75" x2="410" y2="100" stroke="#fff" stroke-width="1.5"/>
  <text x="385" y="92" fill="#aaa" font-family="sans-serif" font-size="12">ib ↓</text>
  <!-- r_pi -->
  <rect x="402" y="100" width="16" height="45" fill="#2d2d2d" stroke="#fff" stroke-width="1.5" rx="2"/>
  <text x="382" y="127" fill="#fff" font-family="sans-serif" font-size="13">rπ</text>
  <text x="425" y="108" fill="#aaa" font-family="sans-serif" font-size="12">+</text>
  <text x="425" y="127" fill="#aaa" font-family="sans-serif" font-size="12">vπ</text>
  <text x="425" y="146" fill="#aaa" font-family="sans-serif" font-size="12">−</text>
  <line x1="410" y1="145" x2="410" y2="175" stroke="#fff" stroke-width="1.5"/>
  <!-- Nguồn dòng gm*vpi -->
  <line x1="505" y1="75" x2="505" y2="105" stroke="#fff" stroke-width="1.5"/>
  <text x="490" y="95" fill="#aaa" font-family="sans-serif" font-size="12">ic ↓</text>
  <circle cx="505" cy="122" r="16" fill="#1e1e1e" stroke="#fff" stroke-width="1.5"/>
  <line x1="505" y1="112" x2="505" y2="130" stroke="#fff" stroke-width="1.5"/>
  <polygon points="505,133 501,126 509,126" fill="#fff"/>
  <text x="526" y="126" fill="#fff" font-family="sans-serif" font-size="12">gm·vπ</text>
  <line x1="505" y1="138" x2="505" y2="175" stroke="#fff" stroke-width="1.5"/>
  <!-- Dây nối chung E -->
  <line x1="410" y1="175" x2="505" y2="175" stroke="#fff" stroke-width="1.5"/>
  <circle cx="458" cy="175" r="2.5" fill="#fff"/>
  <line x1="458" y1="175" x2="458" y2="195" stroke="#fff" stroke-width="1.5"/>
  <text x="440" y="190" fill="#aaa" font-family="sans-serif" font-size="12">ie ↓</text>
  <circle cx="458" cy="209" r="14" fill="#1e1e1e" stroke="#fff" stroke-width="1.5"/>
  <text x="458" y="207" fill="#fff" font-family="sans-serif" font-size="12" text-anchor="middle">+</text>
  <text x="458" y="218" fill="#fff" font-family="sans-serif" font-size="12" text-anchor="middle">−</text>
  <text x="478" y="213" fill="#aaa" font-family="sans-serif" font-size="13">vin</text>
  <!-- RC và vout -->
  <line x1="505" y1="75" x2="625" y2="75" stroke="#fff" stroke-width="1.5"/>
  <circle cx="505" cy="75" r="2.5" fill="#fff"/>
  <circle cx="595" cy="75" r="2.5" fill="#fff"/>
  <rect x="587" y="110" width="16" height="45" fill="#2d2d2d" stroke="#fff" stroke-width="1.5" rx="2"/>
  <line x1="595" y1="75" x2="595" y2="110" stroke="#fff" stroke-width="1.5"/>
  <line x1="595" y1="155" x2="595" y2="235" stroke="#fff" stroke-width="1.5"/>
  <text x="610" y="137" fill="#fff" font-family="sans-serif" font-size="13">RC</text>
  <circle cx="628" cy="75" r="3" fill="#1e1e1e" stroke="#fff" stroke-width="1.5"/>
  <text x="636" y="79" fill="#fff" font-family="sans-serif" font-size="13">vout</text>
  <!-- Đất đáy -->
  <line x1="458" y1="223" x2="458" y2="235" stroke="#fff" stroke-width="1.5"/>
  <line x1="458" y1="235" x2="595" y2="235" stroke="#fff" stroke-width="1.5"/>
  <circle cx="525" cy="235" r="2.5" fill="#fff"/>
  <line x1="525" y1="235" x2="525" y2="248" stroke="#fff" stroke-width="1.5"/>
  <line x1="513" y1="248" x2="537" y2="248" stroke="#fff" stroke-width="1.5"/>
  <line x1="517" y1="253" x2="533" y2="253" stroke="#fff" stroke-width="1.5"/>
  <line x1="521" y1="258" x2="529" y2="258" stroke="#fff" stroke-width="1.5"/>
</svg>

> **Question #5: B chung — Trường hợp cơ bản (Không $R_B$, không $R_E$, $r_o = \infty$)**
>
> Viết công thức tính $R_{in}$, $R_{out}$, $A_v$ và $A_i$ cho mạch khuếch đại B chung khi không có $R_B$, không có $R_E$ và bỏ qua hiệu ứng Early ($r_o = \infty$).

> **Answer #5: B chung — Trường hợp cơ bản (Không $R_B$, không $R_E$, $r_o = \infty$)**
>
> Nhìn vào cực emitter, điện trở $r_\pi$ ở nhánh base bị chia cho $(\beta + 1)$; dòng ra $i_c = \alpha i_e$ cùng pha với điện áp vào $v_{in} = -v_\pi$:
>
> - **Trở kháng vào:**
>   $$R_{in} = \frac{r_\pi}{\beta + 1} = \frac{1}{g_m + \frac{1}{r_\pi}} \approx \frac{1}{g_m}$$
> - **Trở kháng ra:**
>   $$R_{out} = R_C$$
> - **Hệ số khuếch đại dòng điện:**
>   $$A_i = \alpha = \frac{\beta}{\beta + 1} \approx 1$$
> - **Hệ số khuếch đại điện áp:**
>   $$A_v = +g_m R'_C = +\frac{\beta R'_C}{r_\pi}$$

> **Question #6: B chung — Thêm hiệu ứng Early ($r_o$ hữu hạn, không $R_B$, không $R_E$)**
>
> Khi xét thêm điện trở Early $r_o$ nối giữa cực C và cực E trong mạch B chung cơ bản ($R_B = R_E = 0$), các tham số $R_{in}$, $R_{out}$ và $A_v$ được tính như thế nào?

> **Answer #6: B chung — Thêm hiệu ứng Early ($r_o$ hữu hạn, không $R_B$, không $R_E$)**
>
> Lúc này $r_o$ nối trực tiếp từ ngõ ra C về ngõ vào E, tạo đường phản hồi nội từ tải $R'_C$ về cực emitter:
>
> - **Trở kháng vào:**
>   $$R_{in} = r_\pi \parallel \frac{R'_C + r_o}{1 + g_m r_o} \approx \frac{r_\pi}{\beta + 1} \quad (\text{khi } r_o \gg R'_C)$$
> - **Trở kháng ra:** (Vì nguồn $v_{in} = 0$ nối đất cực E nên $r_o$ song song trực tiếp với $R_C$)
>   $$R_{out} = R_C \parallel r_o$$
> - **Hệ số khuếch đại điện áp:**
>   $$A_v = \left(g_m + \frac{1}{r_o}\right)(R'_C \parallel r_o)$$

> **Question #7: B chung — Thêm điện trở $R_E$ (Không $R_B$, $r_o = \infty$)**
>
> Khi có thêm điện trở $R_E$ mắc nối tiếp giữa nguồn tín hiệu $v_{in}$ và cực emitter (bỏ qua $R_B$ và $r_o$), công thức tính $R_{in}$ (từ nguồn), $R_{out}$, $A_v$ và $A_i$ của mạch B chung là gì?

> **Answer #7: B chung — Thêm điện trở $R_E$ (Không $R_B$, $r_o = \infty$)**
>
> Dòng vào từ nguồn đi nối tiếp qua $R_E$ rồi mới vào cực emitter:
>
> - **Trở kháng vào (từ nguồn):**
>   $$R_{in} = R_E + \frac{r_\pi}{\beta + 1} \approx R_E + \frac{1}{g_m}$$
> - **Trở kháng ra:**
>   $$R_{out} = R_C$$
> - **Hệ số khuếch đại dòng điện:**
>   $$A_i = \alpha = \frac{\beta}{\beta + 1}$$
> - **Hệ số khuếch đại điện áp:**
>   $$A_v = +\frac{\beta R'_C}{r_\pi + (\beta + 1)R_E} = +\frac{R'_C}{\frac{1}{g_m} + R_E}$$

> **Question #8: B chung — Thêm điện trở $R_B$ (Và dạng tổng quát có cả $R_B, R_E$, $r_o = \infty$)**
>
> Khi có điện trở $R_B$ mắc giữa chân base và đất AC (bỏ qua $r_o$), công thức tính $R_{in}$, $R_{out}$, $A_v$ và $A_i$ của mạch B chung trong trường hợp chỉ có $R_B$ ($R_E = 0$) và trường hợp tổng quát ($R_B \neq 0, R_E \neq 0$) là gì?

> **Answer #8: B chung — Thêm điện trở $R_B$ (Và dạng tổng quát có cả $R_B, R_E$, $r_o = \infty$)**
>
> Theo quy tắc phản chiếu từ cực base sang cực emitter, điện trở $R_B$ nhìn từ emitter bị chia cho $(\beta + 1)$:
>
> | Tham số | Chỉ có $R_B$ ($R_E = 0, r_o = \infty$) | Tổng quát có cả $R_B$ và $R_E$ ($r_o = \infty$) |
> |---|---|---|
> | **$R_{in}$ (từ nguồn)** | $\dfrac{r_\pi + R_B}{\beta + 1}$ | $R_E + \dfrac{r_\pi + R_B}{\beta + 1}$ |
> | **$R_{out}$** | $R_C$ | $R_C$ |
> | **$A_i$** | $\alpha = \dfrac{\beta}{\beta + 1}$ | $\alpha = \dfrac{\beta}{\beta + 1}$ |
> | **$A_v$ (chính xác)** | $+\dfrac{\beta R'_C}{R_B + r_\pi}$ | $+\dfrac{\beta R'_C}{R_B + r_\pi + (\beta + 1)R_E}$ |
> | **$A_v$ (dạng $1/g_m$)** | $+\dfrac{R'_C}{\frac{1}{g_m} + \frac{R_B}{\beta + 1}}$ | $+\dfrac{R'_C}{\frac{1}{g_m} + R_E + \frac{R_B}{\beta + 1}}$ |

---

#### Đề bài 3: Mạch khuếch đại C chung / Lặp Emitter (Common Collector - CC)

Trình bày công thức tính các tham số xoay chiều ($R_{in}$, $R_{out}$, $A_v$, $A_i$) của mạch khuếch đại **C chung (CC)** dựa trên mô hình tín hiệu nhỏ. Khảo sát lần lượt:
1. Trường hợp lý tưởng cơ bản: Không có $R_B$, có tải $R_E$ ở emitter (để lấy áp ra $v_{out}$), bỏ qua hiệu ứng Early ($r_o = \infty$).
2. Thêm hiệu ứng Early ($r_o$ hữu hạn, không có $R_B$).
3. Khảo sát vai trò của điện trở $R_E$ (và tải $R_L$ song song: $R'_E = R_E \parallel R_L$) trong cấu hình C chung.
4. Thêm điện trở $R_B$ nối tiếp giữa nguồn $v_{in}$ và cực base (bỏ qua $r_o$).

**Ký hiệu quy ước:** Collector nối đất AC, $R'_E = R_E \parallel R_L$ (nếu không nối tải ngoài $R_L$ thì $R'_E = R_E$), $i_e = (\beta+1)i_b$.

<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 680 280" width="680" height="280">
  <rect width="680" height="280" fill="#1e1e1e" rx="8"/>
  <text x="155" y="30" fill="#e0e0e0" font-family="sans-serif" font-size="15" font-weight="bold" text-anchor="middle">Mạch thực tế (CC cơ bản)</text>
  <text x="495" y="30" fill="#e0e0e0" font-family="sans-serif" font-size="15" font-weight="bold" text-anchor="middle">Mạch tương đương tín hiệu nhỏ</text>
  <line x1="330" y1="25" x2="330" y2="260" stroke="#666" stroke-width="1.5" stroke-dasharray="4,4"/>
  <!-- Mạch thực tế -->
  <line x1="155" y1="55" x2="185" y2="55" stroke="#fff" stroke-width="2.5"/>
  <text x="193" y="60" fill="#aaa" font-family="sans-serif" font-size="13">VCC</text>
  <line x1="170" y1="55" x2="170" y2="100" stroke="#fff" stroke-width="1.5"/>
  <!-- BJT Q1 -->
  <line x1="145" y1="95" x2="145" y2="140" stroke="#fff" stroke-width="2.5"/>
  <line x1="145" y1="107" x2="170" y2="100" stroke="#fff" stroke-width="1.5"/>
  <line x1="145" y1="128" x2="170" y2="135" stroke="#fff" stroke-width="1.5"/>
  <polygon points="170,135 160,128 163,137" fill="#fff"/>
  <text x="182" y="122" fill="#fff" font-family="sans-serif" font-size="13">Q1</text>
  <!-- Base nối vin -->
  <line x1="95" y1="117" x2="145" y2="117" stroke="#fff" stroke-width="1.5"/>
  <line x1="95" y1="117" x2="95" y2="145" stroke="#fff" stroke-width="1.5"/>
  <circle cx="95" cy="159" r="14" fill="#1e1e1e" stroke="#fff" stroke-width="1.5"/>
  <text x="95" y="157" fill="#fff" font-family="sans-serif" font-size="12" text-anchor="middle">+</text>
  <text x="95" y="168" fill="#fff" font-family="sans-serif" font-size="12" text-anchor="middle">−</text>
  <text x="65" y="163" fill="#aaa" font-family="sans-serif" font-size="13">vin</text>
  <line x1="95" y1="173" x2="95" y2="230" stroke="#fff" stroke-width="1.5"/>
  <line x1="83" y1="230" x2="107" y2="230" stroke="#fff" stroke-width="1.5"/>
  <line x1="87" y1="235" x2="103" y2="235" stroke="#fff" stroke-width="1.5"/>
  <line x1="91" y1="240" x2="99" y2="240" stroke="#fff" stroke-width="1.5"/>
  <!-- Emitter nối RE và vout -->
  <line x1="170" y1="135" x2="170" y2="165" stroke="#fff" stroke-width="1.5"/>
  <circle cx="170" cy="150" r="2.5" fill="#fff"/>
  <line x1="170" y1="150" x2="230" y2="150" stroke="#fff" stroke-width="1.5"/>
  <circle cx="233" cy="150" r="3" fill="#1e1e1e" stroke="#fff" stroke-width="1.5"/>
  <text x="242" y="154" fill="#fff" font-family="sans-serif" font-size="13">vout</text>
  <rect x="162" y="165" width="16" height="42" fill="#2d2d2d" stroke="#fff" stroke-width="1.5" rx="2"/>
  <text x="186" y="190" fill="#fff" font-family="sans-serif" font-size="13">RE</text>
  <line x1="170" y1="207" x2="170" y2="230" stroke="#fff" stroke-width="1.5"/>
  <line x1="158" y1="230" x2="182" y2="230" stroke="#fff" stroke-width="1.5"/>
  <line x1="162" y1="235" x2="178" y2="235" stroke="#fff" stroke-width="1.5"/>
  <line x1="166" y1="240" x2="174" y2="240" stroke="#fff" stroke-width="1.5"/>
  <!-- Mạch tương đương nhỏ -->
  <circle cx="380" cy="155" r="14" fill="#1e1e1e" stroke="#fff" stroke-width="1.5"/>
  <text x="380" y="153" fill="#fff" font-family="sans-serif" font-size="12" text-anchor="middle">+</text>
  <text x="380" y="164" fill="#fff" font-family="sans-serif" font-size="12" text-anchor="middle">−</text>
  <text x="352" y="159" fill="#aaa" font-family="sans-serif" font-size="13">vin</text>
  <line x1="380" y1="141" x2="380" y2="85" stroke="#fff" stroke-width="1.5"/>
  <line x1="380" y1="85" x2="435" y2="85" stroke="#fff" stroke-width="1.5"/>
  <text x="405" y="76" fill="#aaa" font-family="sans-serif" font-size="12">ib →</text>
  <!-- r_pi -->
  <rect x="427" y="100" width="16" height="42" fill="#2d2d2d" stroke="#fff" stroke-width="1.5" rx="2"/>
  <line x1="435" y1="85" x2="435" y2="100" stroke="#fff" stroke-width="1.5"/>
  <line x1="435" y1="142" x2="435" y2="162" stroke="#fff" stroke-width="1.5"/>
  <text x="410" y="125" fill="#fff" font-family="sans-serif" font-size="13">rπ</text>
  <text x="450" y="108" fill="#aaa" font-family="sans-serif" font-size="12">+</text>
  <text x="450" y="125" fill="#aaa" font-family="sans-serif" font-size="12">vπ</text>
  <text x="450" y="142" fill="#aaa" font-family="sans-serif" font-size="12">−</text>
  <!-- Nguồn dòng gm*vpi nối đất trên (Collector đất AC) -->
  <line x1="513" y1="75" x2="537" y2="75" stroke="#fff" stroke-width="1.5"/>
  <line x1="517" y1="70" x2="533" y2="70" stroke="#fff" stroke-width="1.5"/>
  <line x1="521" y1="65" x2="529" y2="65" stroke="#fff" stroke-width="1.5"/>
  <line x1="525" y1="75" x2="525" y2="105" stroke="#fff" stroke-width="1.5"/>
  <text x="510" y="95" fill="#aaa" font-family="sans-serif" font-size="12">ic ↓</text>
  <circle cx="525" cy="121" r="16" fill="#1e1e1e" stroke="#fff" stroke-width="1.5"/>
  <line x1="525" y1="111" x2="525" y2="129" stroke="#fff" stroke-width="1.5"/>
  <polygon points="525,132 521,125 529,125" fill="#fff"/>
  <text x="546" y="125" fill="#fff" font-family="sans-serif" font-size="12">gm·vπ</text>
  <line x1="525" y1="137" x2="525" y2="162" stroke="#fff" stroke-width="1.5"/>
  <!-- Nút Emitter -->
  <line x1="435" y1="162" x2="625" y2="162" stroke="#fff" stroke-width="1.5"/>
  <circle cx="525" cy="162" r="2.5" fill="#fff"/>
  <circle cx="575" cy="162" r="2.5" fill="#fff"/>
  <circle cx="628" cy="162" r="3" fill="#1e1e1e" stroke="#fff" stroke-width="1.5"/>
  <text x="636" y="166" fill="#fff" font-family="sans-serif" font-size="13">vout</text>
  <text x="552" y="176" fill="#aaa" font-family="sans-serif" font-size="12">ie ↓</text>
  <!-- RE -->
  <rect x="567" y="182" width="16" height="40" fill="#2d2d2d" stroke="#fff" stroke-width="1.5" rx="2"/>
  <line x1="575" y1="162" x2="575" y2="182" stroke="#fff" stroke-width="1.5"/>
  <line x1="575" y1="222" x2="575" y2="240" stroke="#fff" stroke-width="1.5"/>
  <text x="590" y="206" fill="#fff" font-family="sans-serif" font-size="13">RE</text>
  <!-- Đất đáy -->
  <line x1="380" y1="169" x2="380" y2="240" stroke="#fff" stroke-width="1.5"/>
  <line x1="380" y1="240" x2="575" y2="240" stroke="#fff" stroke-width="1.5"/>
  <circle cx="480" cy="240" r="2.5" fill="#fff"/>
  <line x1="480" y1="240" x2="480" y2="252" stroke="#fff" stroke-width="1.5"/>
  <line x1="468" y1="252" x2="492" y2="252" stroke="#fff" stroke-width="1.5"/>
  <line x1="472" y1="257" x2="488" y2="257" stroke="#fff" stroke-width="1.5"/>
  <line x1="476" y1="262" x2="484" y2="262" stroke="#fff" stroke-width="1.5"/>
</svg>

> **Question #9: C chung — Trường hợp cơ bản (Không $R_B$, có $R'_E$, $r_o = \infty$)**
>
> Viết công thức tính $R_{in}$, $R_{out}$, $A_v$ và $A_i$ cho mạch khuếch đại C chung (lặp emitter) khi không có $R_B$ và bỏ qua hiệu ứng Early ($r_o = \infty$).

> **Answer #9: C chung — Trường hợp cơ bản (Không $R_B$, có $R'_E$, $r_o = \infty$)**
>
> Trong mạch C chung, $R'_E$ là điện trở tải tại ngõ ra emitter nên luôn tồn tại để lấy điện áp ra $v_{out} = i_e R'_E$:
>
> - **Trở kháng vào:**
>   $$R_{in} = r_\pi + (\beta + 1)R'_E$$
> - **Trở kháng ra:** (Nhìn từ emitter vào chân base đang nối đất AC qua $r_\pi$)
>   $$R_{out} = R_E \parallel \frac{r_\pi}{\beta + 1} \approx R_E \parallel \frac{1}{g_m}$$
> - **Hệ số khuếch đại dòng điện:**
>   $$A_i = \frac{i_e}{i_b} = \beta + 1$$
> - **Hệ số khuếch đại điện áp:**
>   $$A_v = \frac{(\beta + 1)R'_E}{r_\pi + (\beta + 1)R'_E} = \frac{R'_E}{R'_E + \frac{1}{g_m}} < 1$$

> **Question #10: C chung — Thêm hiệu ứng Early ($r_o$ hữu hạn, không $R_B$)**
>
> Khi xét thêm điện trở Early $r_o$ trong mạch C chung ($R_B = 0$), các tham số $R_{in}$, $R_{out}$, $A_v$ và $A_i$ thay đổi như thế nào?

> **Answer #10: C chung — Thêm hiệu ứng Early ($r_o$ hữu hạn, không $R_B$)**
>
> Vì cực collector của mạch C chung nối đất AC, nên $r_o$ (nối giữa C và E) đơn giản chỉ mắc song song trực tiếp với $R'_E$ ở ngõ ra:
>
> - **Trở kháng vào:**
>   $$R_{in} = r_\pi + (\beta + 1)(R'_E \parallel r_o)$$
> - **Trở kháng ra:**
>   $$R_{out} = R_E \parallel r_o \parallel \frac{r_\pi}{\beta + 1}$$
> - **Hệ số khuếch đại điện áp:** (Thay $R'_E$ bằng $R'_E \parallel r_o$)
>   $$A_v = \frac{(\beta + 1)(R'_E \parallel r_o)}{r_\pi + (\beta + 1)(R'_E \parallel r_o)}$$
> - **Hệ số khuếch đại dòng điện:** (Chia dòng giữa $r_o$ và $R'_E$)
>   $$A_i = (\beta + 1) \cdot \frac{r_o}{r_o + R'_E}$$

> **Question #11: C chung — Vai trò của điện trở $R_E$ và tải ngoài $R_L$ ($R_B = 0, r_o = \infty$)**
>
> Tại sao trong mạch C chung không xét trường hợp $R_E = 0$, và công thức biến đổi ra sao khi có thêm tải ngoài $R_L$ mắc song song với $R_E$?

> **Answer #11: C chung — Vai trò của điện trở $R_E$ và tải ngoài $R_L$ ($R_B = 0, r_o = \infty$)**
>
> - **Nếu $R_E = 0$:** Cực emitter bị nối tắt trực tiếp xuống đất AC, dẫn đến $v_{out} = 0 \Rightarrow A_v = 0$ (mất tác dụng lặp điện áp).
> - **Khi có điện trở $R_E$ định thiên kết hợp tải $R_L$:** Tổng trở tương đương tại cực emitter là $R'_E = R_E \parallel R_L$.
>   - **Trở kháng vào:** $R_{in} = r_\pi + (\beta + 1)(R_E \parallel R_L)$.
>   - **Trở kháng ra (chưa tính $R_L$):** $R_{out} = R_E \parallel \dfrac{r_\pi}{\beta + 1}$.
>   - **Hệ số khuếch đại điện áp:** $A_v = \dfrac{R_E \parallel R_L}{(R_E \parallel R_L) + \frac{1}{g_m}}$.
>   - **Hệ số khuếch đại dòng điện ra tải $R_L$:** $A_i = (\beta + 1) \cdot \dfrac{R_E}{R_E + R_L}$.

> **Question #12: C chung — Thêm điện trở $R_B$ (Tổng quát không hiệu ứng Early, $r_o = \infty$)**
>
> Khi mắc thêm điện trở $R_B$ nối tiếp giữa nguồn tín hiệu $v_{in}$ và cực base của mạch C chung ($r_o = \infty$), công thức tính $R_{in}$ (từ nguồn), $R_{out}$, $A_v$ và $A_i$ là gì?

> **Answer #12: C chung — Thêm điện trở $R_B$ (Tổng quát không hiệu ứng Early, $r_o = \infty$)**
>
> Điện trở $R_B$ cộng nối tiếp ở đầu vào và bị chia cho $(\beta + 1)$ khi nhìn từ ngõ ra emitter:
>
> - **Trở kháng vào (từ nguồn):**
>   $$R_{in} = R_B + r_\pi + (\beta + 1)R'_E$$
> - **Trở kháng ra:**
>   $$R_{out} = R_E \parallel \frac{r_\pi + R_B}{\beta + 1}$$
> - **Hệ số khuếch đại dòng điện:**
>   $$A_i = \beta + 1 \quad \left(\text{hoặc } (\beta + 1)\frac{R_E}{R_E + R_L} \text{ nếu có tải } R_L\right)$$
> - **Hệ số khuếch đại điện áp:**
>   $$A_v = \frac{(\beta + 1)R'_E}{R_B + r_\pi + (\beta + 1)R'_E} = \frac{R'_E}{R'_E + \frac{1}{g_m} + \frac{R_B}{\beta + 1}}$$