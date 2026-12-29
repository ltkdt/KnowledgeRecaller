# Trường điện từ

## Chương 11: Đường dây truyền sóng (Transmission Lines) — Trình bày công thức


### Bài 11.1: Tham số phân bố của đường dây truyền sóng

#### Đề bài

Trình bày công thức: các tham số phân bố $R, L, G, C$ ở tần số cao cho đường dây đồng trục, hai dây song song và đường dây bản phẳng; cùng hai hệ thức liên hệ tổng quát (Bảng 11.1, trang 475).

> **Question #1: Bảng tham số phân bố $R, L, G, C$ của 3 loại đường dây**
>
> Viết công thức $R$ ($\Omega$/m), $L$ (H/m), $G$ (S/m), $C$ (F/m) ở tần số cao ($\delta \ll$ bề dày dẫn) cho cáp đồng trục, hai dây song song và đường dây bản phẳng.

> **Answer #1: Bảng tham số phân bố $R, L, G, C$ của 3 loại đường dây**
>
> | Tham số | Cáp đồng trục ($a, b, c$) | Hai dây song song (bán kính $a$, khoảng cách $d$) | Bản phẳng ($w \gg d$, dày $t$) |
> |---|---|---|---|
> | $R$ ($\Omega$/m) | $\dfrac{1}{2\pi\delta\sigma_c}\left(\dfrac{1}{a} + \dfrac{1}{b}\right)$ | $\dfrac{1}{\pi a \delta \sigma_c}$ | $\dfrac{2}{w\delta\sigma_c}$ |
> | $L$ (H/m) | $\dfrac{\mu}{2\pi}\ln\dfrac{b}{a}$ | $\dfrac{\mu}{\pi}\cosh^{-1}\dfrac{d}{2a}$ | $\dfrac{\mu d}{w}$ |
> | $G$ (S/m) | $\dfrac{2\pi\sigma}{\ln(b/a)}$ | $\dfrac{\pi\sigma}{\cosh^{-1}(d/2a)}$ | $\dfrac{\sigma w}{d}$ |
> | $C$ (F/m) | $\dfrac{2\pi\varepsilon}{\ln(b/a)}$ | $\dfrac{\pi\varepsilon}{\cosh^{-1}(d/2a)}$ | $\dfrac{\varepsilon w}{d}$ |
>
> Với đường dây hai dây, nếu $(d/2a)^2 \gg 1$ thì $\cosh^{-1}(d/2a) \approx \ln(d/a)$. Độ sâu xuyên thấu $\delta = 1/\sqrt{\pi f\mu_c\sigma_c}$.

> **Question #2: Hai hệ thức liên hệ tổng quát của $L, C, G$**
>
> Viết hệ thức giữa $LC$ với $\mu\varepsilon$, và giữa $G/C$ với $\sigma/\varepsilon$. Lưu ý điều kiện về $G$ và $R$.

> **Answer #2: Hai hệ thức liên hệ tổng quát của $L, C, G$**
>
> $$LC = \mu\varepsilon, \qquad \frac{G}{C} = \frac{\sigma}{\varepsilon}$$
>
> Lưu ý quan trọng: $G$ là điện dẫn rò qua **điện môi giữa hai dây**, còn $R$ là điện trở dọc theo **dây dẫn** (kim loại), nên nói chung $G \ne 1/R$.


### Bài 11.2: Phương trình truyền sóng (điện báo) và các loại đường dây

#### Đề bài

Trình bày công thức: phương trình điện báo dạng thời gian và phasor, hằng số truyền $\gamma$, trở kháng đặc tính $Z_0$, cùng bảng so sánh đường dây tổng quát, không tổn hao và không méo (Mục 11.3, trang 477–482).

> **Question #1: Phương trình điện báo và nghiệm sóng tiến, lùi**
>
> Viết phương trình điện báo dạng phasor cho $V_s(z), I_s(z)$, hằng số truyền $\gamma$ và trở kháng đặc tính $Z_0$.

> **Answer #1: Phương trình điện báo và nghiệm sóng tiến, lùi**
>
> Dạng thời gian:
>
> $$-\frac{\partial V}{\partial z} = RI + L\frac{\partial I}{\partial t}, \qquad -\frac{\partial I}{\partial z} = GV + C\frac{\partial V}{\partial t}$$
>
> Dạng phasor (thừa số $e^{j\omega t}$):
>
> $$-\frac{dV_s}{dz} = (R + j\omega L)I_s, \qquad -\frac{dI_s}{dz} = (G + j\omega C)V_s$$
>
> Phương trình sóng: $\dfrac{d^2 V_s}{dz^2} - \gamma^2 V_s = 0$ và $\dfrac{d^2 I_s}{dz^2} - \gamma^2 I_s = 0$, với:
>
> $$\gamma = \alpha + j\beta = \sqrt{(R + j\omega L)(G + j\omega C)}$$
>
> $$Z_0 = \frac{V_0^+}{I_0^+} = -\frac{V_0^-}{I_0^-} = \sqrt{\frac{R + j\omega L}{G + j\omega C}} = R_0 + jX_0, \qquad Y_0 = \frac{1}{Z_0}$$
>
> Nghiệm tổng quát: $V_s(z) = V_0^+ e^{-\gamma z} + V_0^- e^{\gamma z}$ và $I_s(z) = \dfrac{V_0^+}{Z_0} e^{-\gamma z} - \dfrac{V_0^-}{Z_0} e^{\gamma z}$. Vận tốc pha $u = \omega/\beta = f\lambda$, bước sóng $\lambda = 2\pi/\beta$.

> **Question #2: Bảng so sánh đường dây tổng quát, không tổn hao và không méo**
>
> Viết $\alpha, \beta, R_0, X_0, u$ cho ba trường hợp trong Bảng 11.2 (trang 482).

> **Answer #2: Bảng so sánh đường dây tổng quát, không tổn hao và không méo**
>
> | Loại đường dây | Điều kiện | $\alpha$ | $\beta$ | $Z_0 = R_0 + jX_0$ | $u = \omega/\beta$ |
> |---|---|---|---|---|---|
> | Tổng quát (có tổn hao) | $R, G \ne 0$ | $\operatorname{Re}\gamma$ | $\operatorname{Im}\gamma$ | $\sqrt{\dfrac{R+j\omega L}{G+j\omega C}}$ | $\omega/\beta$ |
> | Không tổn hao (Lossless) | $R = 0, G = 0$ | $0$ | $\omega\sqrt{LC}$ | $\sqrt{L/C}$ ($X_0 = 0$) | $1/\sqrt{LC}$ |
> | Không méo (Distortionless) | $R/L = G/C$ | $\sqrt{RG}$ | $\omega\sqrt{LC}$ | $\sqrt{R/G} = \sqrt{L/C}$ ($X_0 = 0$) | $1/\sqrt{LC}$ |
>
> Đường dây không méo vẫn có suy hao ($\alpha = \sqrt{RG} > 0$) nhưng $\alpha$ và $u$ **không phụ thuộc tần số**, nên các thành phần hài của tín hiệu giữ nguyên tỉ lệ biên độ và không bị méo pha.


### Bài 11.3: Trở kháng vào, hệ số phản xạ, tỉ số sóng đứng và công suất

#### Đề bài

Trình bày công thức: trở kháng vào $Z_{in}$ của đường dây dài $\ell$ nối tải $Z_L$, hệ số phản xạ $\Gamma_L$, tỉ số sóng đứng $s$, công suất trung bình $P_{ave}$ và các trường hợp đặc biệt (ngắn mạch, hở mạch, phối hợp tải) (Mục 11.4, trang 484–490).

> **Question #1: Trở kháng vào $Z_{in}$ của đường dây có tổn hao và không tổn hao**
>
> Viết công thức $Z_{in}$ tại khoảng cách $\ell$ tính từ tải $Z_L$ cho hai trường hợp.

> **Answer #1: Trở kháng vào $Z_{in}$ của đường dây có tổn hao và không tổn hao**
>
> - Đường dây có tổn hao ($\gamma = \alpha + j\beta$):
>
> $$Z_{in} = Z_0\left[\frac{Z_L + Z_0\tanh\gamma\ell}{Z_0 + Z_L\tanh\gamma\ell}\right]$$
>
> - Đường dây không tổn hao ($\alpha = 0 \Rightarrow \tanh j\beta\ell = j\tan\beta\ell$):
>
> $$Z_{in} = Z_0\left[\frac{Z_L + jZ_0\tan\beta\ell}{Z_0 + jZ_L\tan\beta\ell}\right]$$
>
> Điện áp, dòng điện tại đầu phát ($z = 0$): $V_0 = \dfrac{Z_{in}}{Z_{in} + Z_g}V_g$, $I_0 = \dfrac{V_g}{Z_{in} + Z_g}$; tách sóng: $V_0^+ = \frac{1}{2}(V_0 + Z_0 I_0)$, $V_0^- = \frac{1}{2}(V_0 - Z_0 I_0)$.

> **Question #2: Hệ số phản xạ $\Gamma$, tỉ số sóng đứng $s$ và công suất truyền**
>
> Viết $\Gamma_L$, $\Gamma(\ell')$, $s$, $|Z_{in}|_{\max/\min}$ và $P_{ave}$ trên đường dây không tổn hao.

> **Answer #2: Hệ số phản xạ $\Gamma$, tỉ số sóng đứng $s$ và công suất truyền**
>
> $$\Gamma_L = \frac{V_0^-}{V_0^+} = \frac{Z_L - Z_0}{Z_L + Z_0}, \qquad \Gamma(\ell') = \Gamma_L e^{-2\gamma\ell'}$$
>
> (Hệ số phản xạ dòng điện bằng $-\Gamma_L$.)
>
> $$s = \frac{V_{\max}}{V_{\min}} = \frac{I_{\max}}{I_{\min}} = \frac{1 + |\Gamma_L|}{1 - |\Gamma_L|}, \qquad |\Gamma_L| = \frac{s - 1}{s + 1}$$
>
> $$|Z_{in}|_{\max} = sZ_0, \qquad |Z_{in}|_{\min} = \frac{Z_0}{s}$$
>
> Công suất trung bình truyền tới tải (đường dây không tổn hao, $Z_0$ thực):
>
> $$P_{ave} = \frac{|V_0^+|^2}{2Z_0}\left(1 - |\Gamma_L|^2\right) = P_i - P_r$$

> **Question #3: Đường dây ngắn mạch, hở mạch và phối hợp trở kháng**
>
> Viết $Z_{in}, \Gamma_L, s$ cho $Z_L = 0$, $Z_L = \infty$, $Z_L = Z_0$ và hệ thức giữa $Z_{sc}$ và $Z_{oc}$.

> **Answer #3: Đường dây ngắn mạch, hở mạch và phối hợp trở kháng**
>
> - **Ngắn mạch** ($Z_L = 0$): $Z_{sc} = jZ_0\tan\beta\ell$, $\Gamma_L = -1$, $s = \infty$.
> - **Hở mạch** ($Z_L = \infty$): $Z_{oc} = -jZ_0\cot\beta\ell$, $\Gamma_L = +1$, $s = \infty$.
> - **Phối hợp trở kháng** ($Z_L = Z_0$): $Z_{in} = Z_0$, $\Gamma_L = 0$, $s = 1$ (không phản xạ, truyền công suất tối đa).
>
> Hệ thức đo $Z_0$ từ thí nghiệm ngắn mạch và hở mạch:
>
> $$Z_{sc} Z_{oc} = Z_0^2 \implies Z_0 = \sqrt{Z_{sc} Z_{oc}}$$


### Bài 11.4: Đồ thị Smith (The Smith Chart)

#### Đề bài

Trình bày công thức và cấu trúc tối thiểu của đồ thị Smith: ánh xạ $\Gamma(z)$, phương trình họ vòng tròn $r$ và $x$, vòng tròn SWR, quy tắc quay WTG/WTL và phép chuyển sang đồ thị dẫn nạp $y$ (Mục 11.5, trang 492–499).

> **Question #1: Phương trình các vòng tròn trên đồ thị Smith và sơ đồ tối thiểu**
>
> Viết $\Gamma$ theo trở kháng chuẩn hóa $z = Z/Z_0 = r + jx$, tâm/bán kính vòng tròn $r$, vòng tròn $x$, và vòng tròn $s$.

> **Answer #1: Phương trình các vòng tròn trên đồ thị Smith và sơ đồ tối thiểu**
>
> Với $z = Z/Z_0 = r + jx$:
>
> $$\Gamma = \Gamma_r + j\Gamma_i = \frac{z - 1}{z + 1} \iff z = \frac{1 + \Gamma}{1 - \Gamma}$$
>
> - **Vòng tròn điện trở không đổi ($r$-circle)**: tâm $\left(\dfrac{r}{1+r}, 0\right)$, bán kính $\dfrac{1}{1+r}$.
> - **Vòng tròn điện kháng không đổi ($x$-circle)**: tâm $\left(1, \dfrac{1}{x}\right)$, bán kính $\dfrac{1}{|x|}$. Nửa trên là cảm kháng ($+jx$), nửa dưới là dung kháng ($-jx$).
> - **Vòng tròn sóng đứng ($s$-circle)**: tâm $(0, 0)$, bán kính $|\Gamma| = \dfrac{s-1}{s+1}$; cắt trục thực dương tại $r = s$ ($V_{\max}, Z_{\max}$) và trục thực âm tại $r = 1/s$ ($V_{\min}, Z_{\min}$).
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="-20 0 350 272" width="350" height="272" role="img" aria-label="Sơ đồ tối thiểu đồ thị Smith">
>   <g stroke="currentColor" fill="none" font-family="sans-serif" font-size="10">
>     <circle cx="140" cy="128" r="100" stroke-width="1.5"/>
>     <line x1="40" y1="128" x2="240" y2="128" stroke-width="0.8" stroke-opacity="0.6"/>
>     <line x1="140" y1="28" x2="140" y2="228" stroke-width="0.6" stroke-opacity="0.25" stroke-dasharray="3 3"/>
>     <circle cx="190.0" cy="128" r="50.0" stroke-width="1.2" stroke-opacity="0.9"/>
>     <text x="143.0" y="140.0" fill="currentColor" stroke="none" font-size="9" text-anchor="start">r=1</text>
>     <circle cx="173.3" cy="128" r="66.7" stroke-width="0.8" stroke-opacity="0.45"/>
>     <text x="109.7" y="140.0" fill="currentColor" stroke="none" font-size="9" text-anchor="start">0.5</text>
>     <circle cx="206.7" cy="128" r="33.3" stroke-width="0.8" stroke-opacity="0.45"/>
>     <text x="176.3" y="140.0" fill="currentColor" stroke="none" font-size="9" text-anchor="start">2</text>
>     <circle cx="140" cy="128" r="42.9" stroke-width="1.3" stroke-dasharray="5 3"/>
>     <circle cx="40.0" cy="128.0" r="3" fill="currentColor" stroke="none"/>
>     <text x="36.0" y="122.0" fill="currentColor" stroke="none" font-size="9" text-anchor="end">P_sc (z=0)</text>
>     <circle cx="240.0" cy="128.0" r="3" fill="currentColor" stroke="none"/>
>     <text x="244.0" y="122.0" fill="currentColor" stroke="none" font-size="9" text-anchor="start">P_oc (z=∞)</text>
>     <circle cx="140.0" cy="128.0" r="3" fill="currentColor" stroke="none"/>
>     <text x="137.0" y="122.0" fill="currentColor" stroke="none" font-size="9" text-anchor="end">1</text>
>     <text x="186.0" y="139.0" fill="currentColor" stroke="none" font-size="8" text-anchor="start">V_max (s)</text>
>     <text x="94.0" y="139.0" fill="currentColor" stroke="none" font-size="8" text-anchor="end">V_min (1/s)</text>
>     <text x="140.0" y="20.0" fill="currentColor" stroke="none" font-size="9" text-anchor="middle">+jx (cảm)</text>
>     <text x="140.0" y="242.0" fill="currentColor" stroke="none" font-size="9" text-anchor="middle">-jx (dung)</text>
>     <path d="M 78.1 39.5 A 108.0 108.0 0 0 1 201.9 39.5" stroke-width="1.1"/>
>     <text x="140.0" y="10.0" fill="currentColor" stroke="none" font-size="9" text-anchor="middle">WTG → (λ/2 mỗi vòng)</text>
>     <path d="M 78.1 216.5 A 108.0 108.0 0 0 0 201.9 216.5" stroke-width="1.1"/>
>     <text x="140.0" y="252.0" fill="currentColor" stroke="none" font-size="9" text-anchor="middle">← WTL</text>
>   </g>
> </svg>
>
> *(Hình minh họa tương đối: đường tròn ngoài $|\Gamma|=1$, vòng $r=1$ đậm, vòng phụ $r=0.5, 2$, và vòng SWR đứt nét.)*

> **Question #2: Quy tắc quay trên đồ thị Smith và chuyển sang dẫn nạp $y$**
>
> Nêu chiều quay về nguồn (WTG), về tải (WTL), quy đổi góc–bước sóng, và cách tìm $y = 1/z$ trên đồ thị Smith.

> **Answer #2: Quy tắc quay trên đồ thị Smith và chuyển sang dẫn nạp $y$**
>
> - Quay **theo chiều kim đồng hồ** = đi về phía **nguồn phát** (WTG — *toward generator*), ứng với $\theta_\Gamma$ giảm $2\beta\ell$.
> - Quay **ngược chiều kim đồng hồ** = đi về phía **tải** (WTL — *toward load*).
> - **1 vòng đầy đủ** ($360^\circ$) tương ứng $\Delta\ell = \lambda/2$; do đó $\lambda \leftrightarrow 720^\circ$ (tức $1^\circ = \lambda/720$).
> - **Chuyển sang dẫn nạp chuẩn hóa** $y = Y/Y_0 = g + jb = 1/z$: lấy điểm **đối xứng qua tâm** (quay $180^\circ$, tức $\lambda/4$) trên cùng vòng tròn SWR $s$. Khi dùng như đồ thị dẫn nạp, $P_{sc}$ ở $(+1, 0)$ ($y_{sc} = \infty$) và $P_{oc}$ ở $(-1, 0)$ ($y_{oc} = 0$).


### Bài 11.5: Ứng dụng phối hợp trở kháng (biến áp $\lambda/4$, stub đơn, đường dây có khe)

#### Đề bài

Trình bày công thức và quy trình cho: biến áp một phần tư bước sóng ($\lambda/4$), phối hợp trở kháng bằng đoạn dây chêm ngắn mạch đơn (single-stub tuner) và phép đo trở kháng tải bằng đường dây có khe (slotted line) (Mục 11.6, trang 505–510).

> **Question #1: Biến áp một phần tư bước sóng ($\lambda/4$)**
>
> Viết trở kháng vào khi $\ell = \lambda/4$ và trở kháng đặc tính $Z'_0$ của đoạn biến áp $\lambda/4$ để phối hợp tải thực $Z_L$ với đường dây $Z_0$.

> **Answer #1: Biến áp một phần tư bước sóng ($\lambda/4$)**
>
> Với $\ell = \lambda/4 \Rightarrow \beta\ell = \pi/2$:
>
> $$Z_{in} = \frac{Z_0^2}{Z_L} \iff z_{in} = \frac{1}{z_L} = y_L$$
>
> Để phối hợp tải thuần trở $Z_L$ với đường dây $Z_0$, chèn đoạn đường dây dài $\lambda/4$ có trở kháng đặc tính:
>
> $$Z'_0 = \sqrt{Z_0 Z_L}$$
>
> Nhược điểm: chỉ phối hợp chính xác ở một tần số (băng hẹp) và yêu cầu tải thực.

> **Question #2: Quy trình phối hợp bằng đoạn dây chêm đơn ngắn mạch (single-stub)**
>
> Nêu các bước tìm khoảng cách đặt stub $\ell$ và chiều dài stub ngắn mạch $d$ trên đồ thị dẫn nạp Smith.

> **Answer #2: Quy trình phối hợp bằng đoạn dây chêm đơn ngắn mạch (single-stub)**
>
> Người ta thường dùng stub **mắc song song** và **ngắn mạch** (ít bức xạ hơn hở mạch). Trên đồ thị dẫn nạp Smith ($y = Y/Y_0$):
>
> 1. Xác định $z_L = Z_L/Z_0$, lấy đối xứng qua tâm tìm $y_L$.
> 2. Vẽ vòng tròn SWR đi qua $y_L$; tìm hai giao điểm $A$ ($y_A = 1 + jb$) và $B$ ($y_B = 1 - jb$) với vòng tròn $g = 1$.
> 3. Quay **theo chiều kim đồng hồ (WTG)** từ $y_L$ đến $A$ và $B$ được hai khoảng cách đặt stub $\ell_A, \ell_B$.
> 4. Để khử phần ảo, chọn dẫn nạp stub $y_{sA} = -jb$ và $y_{sB} = +jb$. Quay WTG từ điểm ngắn mạch $y_{sc} = \infty$ tại $(1, 0)$ đến điểm $y_{sA}$ (hoặc $y_{sB}$) trên vòng biên $|\Gamma|=1$ được chiều dài stub $d_A, d_B$.
>
> Luôn có **2 nghiệm** $(\ell_A, d_A)$ và $(\ell_B, d_B)$ thỏa $d_A + d_B = \lambda/2$. Sau phối hợp: $s = 1$ (bên trái stub), $s$ giữ nguyên (giữa tải và stub), $s = \infty$ (trong stub).

> **Question #3: Nguyên lý đo $Z_L$ bằng đường dây có khe (slotted line)**
>
> Tóm tắt các bước đo $s$, $\lambda$ và xác định vị trí $z_L$ trên đồ thị Smith.

> **Answer #3: Nguyên lý đo $Z_L$ bằng đường dây có khe (slotted line)**
>
> 1. Mắc tải $Z_L$: đo tỉ số sóng đứng $s = V_{\max}/V_{\min}$ và ghi vị trí các cực tiểu điện áp $V_{\min}$ (sắc nét hơn $V_{\max}$). Khoảng cách giữa hai $V_{\min}$ liên tiếp bằng $\lambda/2$.
> 2. Thay tải bằng **ngắn mạch**: ghi vị trí $V_{\min}$ tham chiếu (đại diện vị trí tải).
> 3. Tính độ dịch $\ell$ từ vị trí $V_{\min}$ tham chiếu (ngắn mạch) tới $V_{\min}$ khi có tải:
>    - Nếu $V_{\min}$ (có tải) nằm **về phía nguồn** so với mốc: quay từ điểm $V_{\min}$ ($180^\circ$) **ngược chiều kim đồng hồ (WTL)** một đoạn $\ell$ (theo tỉ lệ $\lambda$).
>    - Nếu nằm **về phía tải** so với mốc: quay **theo chiều kim đồng hồ (WTG)** một đoạn $\ell$.
> 4. Đọc $z_L$ tại giao điểm với vòng tròn SWR $s$, rồi tính $Z_L = z_L Z_0$.


### Bài 11.6: Quá độ trên đường dây truyền sóng (Sơ đồ phản xạ)

#### Đề bài

Trình bày công thức: điện áp/dòng điện ban đầu tại $t = 0^+$, thời gian truyền $t_1$, hệ số phản xạ tại nguồn $\Gamma_G$ và tải $\Gamma_L$, quy tắc sơ đồ mạng tinh thể (bounce diagram) và giá trị xác lập khi $t \to \infty$ (Mục 11.7, trang 512–514).

> **Question #1: Giá trị ban đầu, thời gian truyền và các hệ số phản xạ**
>
> Viết $V_0, I_0$, $t_1$, $\Gamma_L$, $\Gamma_G$ và giá trị xác lập $V_\infty, I_\infty$ cho đường dây không tổn hao nối nguồn DC $V_g$ có nội trở $Z_g$ tới tải $Z_L$.

> **Answer #1: Giá trị ban đầu, thời gian truyền và các hệ số phản xạ**
>
> Tại $t = 0^+$, nguồn phát chỉ "thấy" trở kháng đặc tính $Z_0$:
>
> $$I_0 = I(0, 0^+) = \frac{V_g}{Z_g + Z_0}, \qquad V_0 = V(0, 0^+) = \frac{Z_0}{Z_g + Z_0}V_g$$
>
> Thời gian truyền một chiều: $t_1 = \dfrac{\ell}{u}$ với $u = \dfrac{1}{\sqrt{LC}}$.
>
> Hệ số phản xạ điện áp tại tải và tại nguồn:
>
> $$\Gamma_L = \frac{Z_L - Z_0}{Z_L + Z_0}, \qquad \Gamma_G = \frac{Z_g - Z_0}{Z_g + Z_0}$$
>
> Hệ số phản xạ **dòng điện** đổi dấu: $-\Gamma_L$ tại tải và $-\Gamma_G$ tại nguồn.
>
> Giá trị xác lập khi $t \to \infty$ (mạch DC bỏ qua đường dây):
>
> $$V_\infty = \frac{Z_L}{Z_g + Z_L}V_g, \qquad I_\infty = \frac{V_g}{Z_g + Z_L}$$

> **Question #2: Quy tắc đọc sơ đồ phản xạ (bounce diagram)**
>
> Giải thích cách cộng sóng trên sơ đồ phản xạ cho $V(0, t), V(\ell, t)$ và $I(0, t), I(\ell, t)$.

> **Answer #2: Quy tắc đọc sơ đồ phản xạ (bounce diagram)**
>
> Mỗi lần sóng chạm đầu $z = \ell$ (tại $t_1, 3t_1, 5t_1, \dots$) thì biên độ nhân với $\Gamma_L$ (điện áp) hoặc $-\Gamma_L$ (dòng điện); mỗi lần chạm đầu $z = 0$ (tại $2t_1, 4t_1, 6t_1, \dots$) thì nhân với $\Gamma_G$ (điện áp) hoặc $-\Gamma_G$ (dòng điện).
>
> - Điện áp tại đầu nguồn ở $2t_1$: $V(0, 2t_1) = (1 + \Gamma_L + \Gamma_G\Gamma_L)V_0$.
> - Dòng điện tại đầu nguồn ở $2t_1$: $I(0, 2t_1) = (1 - \Gamma_L + \Gamma_G\Gamma_L)I_0$.
> - Tổng quát, giá trị tại đầu $z = 0$ hoặc $z = \ell$ ở thời điểm $t$ bằng tổng tất cả các tia đi tới/đi ra tại đầu đó xảy ra **trước hoặc tại $t$**. Với xung có độ rộng hữu hạn $T_p > 2t_1$, các xung tới và phản xạ sẽ **chồng lấn nhau**.


### Bài 11.7: Đường dây vi dải (Microstrip Transmission Lines)

#### Đề bài

Trình bày công thức thực nghiệm: độ điện thẩm tương đối hiệu dụng $\varepsilon_{\text{eff}}$, trở kháng đặc tính $Z_0$, công thức thiết kế $w/h$, hằng số pha/vận tốc pha, và suy hao dẫn $\alpha_c$, suy hao điện môi $\alpha_d$ (Mục 11.8, trang 524–526).

> **Question #1: $\varepsilon_{\text{eff}}$ và $Z_0$ của đường dây vi dải**
>
> Viết công thức tính $\varepsilon_{\text{eff}}$ và $Z_0$ theo tỉ số $w/h$ (độ rộng đường mạch / bề dày đế điện môi $\varepsilon_r$).

> **Answer #1: $\varepsilon_{\text{eff}}$ và $Z_0$ của đường dây vi dải**
>
> Do trường phân bố cả trong không khí và đế điện môi (mode tựa-TEM), $1 < \varepsilon_{\text{eff}} < \varepsilon_r$:
>
> $$\varepsilon_{\text{eff}} = \frac{\varepsilon_r + 1}{2} + \frac{\varepsilon_r - 1}{2\sqrt{1 + 12h/w}}$$
>
> Trở kháng đặc tính $Z_0$:
>
> $$Z_0 = \begin{cases} \dfrac{60}{\sqrt{\varepsilon_{\text{eff}}}}\ln\left(\dfrac{8h}{w} + \dfrac{w}{4h}\right), & w/h \le 1 \\[10pt] \dfrac{120\pi}{\sqrt{\varepsilon_{\text{eff}}}\left[\dfrac{w}{h} + 1.393 + 0.667\ln\left(\dfrac{w}{h} + 1.444\right)\right]}, & w/h \ge 1 \end{cases}$$
>
> *Lưu ý*: Phương trình (11.71a) trang 525 của Sadiku in nhầm $w/h$ ở số hạng thứ hai trong $\ln$; công thức đúng (khớp Ví dụ 11.11 và Bài tập 11.10 của chính sách) là $w/(4h)$.

> **Question #2: Công thức thiết kế $w/h$ từ $Z_0$ và $\varepsilon_r$**
>
> Viết biểu thức tổng hợp $w/h$ theo hai hằng số phụ $A, B$.

> **Answer #2: Công thức thiết kế $w/h$ từ $Z_0$ và $\varepsilon_r$**
>
> $$\frac{w}{h} = \begin{cases} \dfrac{8e^A}{e^{2A} - 2}, & w/h < 2 \\[10pt] \dfrac{2}{\pi}\left\{B - 1 - \ln(2B - 1) + \dfrac{\varepsilon_r - 1}{2\varepsilon_r}\left[\ln(B - 1) + 0.39 - \dfrac{0.61}{\varepsilon_r}\right]\right\}, & w/h > 2 \end{cases}$$
>
> trong đó:
>
> $$A = \frac{Z_0}{60}\sqrt{\frac{\varepsilon_r + 1}{2}} + \frac{\varepsilon_r - 1}{\varepsilon_r + 1}\left(0.23 + \frac{0.11}{\varepsilon_r}\right), \qquad B = \frac{60\pi^2}{Z_0\sqrt{\varepsilon_r}}$$
>
> *(Ghi chú: Sadiku trang 526 in nhầm $\sqrt{(\varepsilon_r - 1)/2}$ trong công thức $A$; công thức chuẩn từ Pozar/Hammerstad là $\sqrt{(\varepsilon_r + 1)/2}$.)*

> **Question #3: Hằng số pha, vận tốc pha và suy hao $\alpha_c, \alpha_d$**
>
> Viết $\beta, u$, suy hao dẫn $\alpha_c$ (dB/m) và suy hao điện môi $\alpha_d$ (dB/m) của vi dải.

> **Answer #3: Hằng số pha, vận tốc pha và suy hao $\alpha_c, \alpha_d$**
>
> $$\beta = \frac{\omega\sqrt{\varepsilon_{\text{eff}}}}{c}, \qquad u = \frac{c}{\sqrt{\varepsilon_{\text{eff}}}}, \qquad \lambda = \frac{u}{f} = \frac{c}{f\sqrt{\varepsilon_{\text{eff}}}}$$
>
> *(Sadiku trang 526 pt. 11.74 in thiếu dấu căn $\sqrt{\varepsilon_{\text{eff}}}$, dù Ví dụ 11.10(c) và 11.11 đều dùng đúng $\sqrt{\varepsilon_{\text{eff}}}$.)*
>
> Suy hao (tính bằng **dB/m**):
>
> $$\alpha_c \approx 8.686\,\frac{R_s}{w Z_0}, \qquad \alpha_d \approx 27.3\,\frac{(\varepsilon_{\text{eff}} - 1)\varepsilon_r}{(\varepsilon_r - 1)\varepsilon_{\text{eff}}}\,\frac{\tan\theta}{\lambda}, \qquad \alpha = \alpha_c + \alpha_d$$
>
> với $R_s = \dfrac{1}{\sigma_c\delta} = \sqrt{\dfrac{\pi f\mu_0}{\sigma_c}}$ là điện trở mặt của đường mạch rộng $w$, và $\tan\theta = \sigma/(\omega\varepsilon)$ là tang góc tổn hao của đế điện môi.
