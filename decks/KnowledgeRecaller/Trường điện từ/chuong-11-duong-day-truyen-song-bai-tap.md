# Trường điện từ

## Chương 11: Đường dây truyền sóng (Transmission Lines) — Bài tập có lời giải


### Bài 11.1: Tìm $L$ và $C$ của đường dây không khí (Ví dụ 11.1)

#### Đề bài

Một đường dây truyền sóng không khí (không tổn hao) có trở kháng đặc tính $Z_0 = 70\ \Omega$ và hằng số pha $\beta = 3$ rad/m tại tần số $100$ MHz. Hãy tính điện cảm $L$ và điện dung $C$ trên mỗi mét dài của đường dây. (Ví dụ 11.1, trang 482)

> **Question #1: Tính $C$ và $L$ từ $Z_0$ và $\beta$**
>
> Dùng $Z_0 = \sqrt{L/C}$ và $\beta = \omega\sqrt{LC}$ để rút ra $C$ và $L$.

> **Answer #1: Tính $C$ và $L$ từ $Z_0$ và $\beta$**
>
> Vì đường dây không tổn hao ($R = G = 0$), ta có:
>
> $$\frac{\beta}{Z_0} = \frac{\omega\sqrt{LC}}{\sqrt{L/C}} = \omega C \implies C = \frac{\beta}{\omega Z_0}$$
>
> Với $\omega = 2\pi(100\times 10^6) = 2\pi\times 10^8$ rad/s:
>
> $$C = \frac{3}{(2\pi\times 10^8)(70)} = 68.21\ \text{pF/m}$$
>
> $$L = Z_0^2 C = 70^2 \times 68.21\times 10^{-12} = 334.2\ \text{nH/m}$$
>
> Khớp đáp số sách ($68.2$ pF/m, $334.2$ nH/m).


### Bài 11.2: Tìm $R, L, G, C$ của đường dây có tổn hao (Bài tập 11.1)

#### Đề bài

Một đường dây truyền sóng làm việc ở $500$ MHz có $Z_0 = 80\ \Omega$, $\alpha = 0.04$ Np/m và $\beta = 1.5$ rad/m. Hãy tìm các tham số đường dây $R, L, G, C$. (Bài tập 11.1, trang 483)

> **Question #1: Tìm $R, L, G, C$ từ $\gamma$ và $Z_0$**
>
> Dùng hai hệ thức $\gamma Z_0 = R + j\omega L$ và $\gamma/Z_0 = G + j\omega C$.

> **Answer #1: Tìm $R, L, G, C$ từ $\gamma$ và $Z_0$**
>
> Với $\gamma = 0.04 + j1.5\ \text{m}^{-1}$ và $Z_0 = 80\ \Omega$:
>
> $$R + j\omega L = \gamma Z_0 = (0.04 + j1.5)(80) = 3.2 + j120\ \Omega/\text{m}$$
>
> $$G + j\omega C = \frac{\gamma}{Z_0} = \frac{0.04 + j1.5}{80} = 5\times 10^{-4} + j0.01875\ \text{S/m}$$
>
> Với $\omega = 2\pi(500\times 10^6) = \pi\times 10^9$ rad/s:
>
> - $R = 3.2\ \Omega/\text{m}$
> - $L = \dfrac{120}{\pi\times 10^9} = 38.20\ \text{nH/m}$
> - $G = 5\times 10^{-4}\ \text{S/m}$
> - $C = \dfrac{0.01875}{\pi\times 10^9} = 5.97\ \text{pF/m}$
>
> Khớp đáp số sách.


### Bài 11.3: Đường dây không méo (Ví dụ 11.2)

#### Đề bài

Một đường dây không méo có $Z_0 = 60\ \Omega$, $\alpha = 20$ mNp/m và $u = 0.6c$. Hãy tìm $R, L, G, C$ và bước sóng $\lambda$ ở $100$ MHz. (Ví dụ 11.2, trang 483)

> **Question #1: Xác định $R, L, G, C$ và $\lambda$**
>
> Áp dụng các công thức đặc biệt cho điều kiện không méo $R/L = G/C$: $\alpha = \sqrt{RG}$, $Z_0 = \sqrt{R/G} = \sqrt{L/C}$, $u = 1/\sqrt{LC}$.

> **Answer #1: Xác định $R, L, G, C$ và $\lambda$**
>
> Với $\alpha = 0.02$ Np/m, $Z_0 = 60\ \Omega$, $u = 0.6(3\times 10^8) = 1.8\times 10^8$ m/s:
>
> - $R = \alpha Z_0 = 0.02 \times 60 = 1.2\ \Omega/\text{m}$
> - $G = \dfrac{\alpha}{Z_0} = \dfrac{0.02}{60} = 333.3\ \mu\text{S/m}$
> - $L = \dfrac{Z_0}{u} = \dfrac{60}{1.8\times 10^8} = 333.3\ \text{nH/m}$
> - $C = \dfrac{1}{u Z_0} = \dfrac{1}{(1.8\times 10^8)(60)} = 92.59\ \text{pF/m}$
> - $\lambda = \dfrac{u}{f} = \dfrac{1.8\times 10^8}{10^8} = 1.8\ \text{m}$


### Bài 11.4: Đường dây điện thoại ở 1 kHz (Bài tập 11.2)

#### Đề bài

Một đường dây điện thoại có $R = 30\ \Omega$/km, $L = 100$ mH/km, $G = 0$, $C = 20\ \mu$F/km. Tại $f = 1$ kHz, hãy tính (a) trở kháng đặc tính $Z_0$, (b) hằng số truyền $\gamma$, (c) vận tốc pha $u$. (Bài tập 11.2, trang 484)

> **Question #1: Tính $Z_0$, $\gamma$ và $u$**
>
> Đổi các tham số về đơn vị trên mỗi mét rồi áp dụng công thức tổng quát với $\omega = 2\pi(10^3)$ rad/s.

> **Answer #1: Tính $Z_0$, $\gamma$ và $u$**
>
> Trên 1 mét: $R = 0.03\ \Omega$/m, $L = 10^{-4}$ H/m, $G = 0$, $C = 2\times 10^{-8}$ F/m. Với $\omega = 2000\pi$ rad/s:
>
> - $R + j\omega L = 0.03 + j0.6283 = 0.6290\angle 87.27^\circ\ \Omega/\text{m}$
> - $G + j\omega C = j1.2566\times 10^{-4} = 1.2566\times 10^{-4}\angle 90^\circ\ \text{S/m}$
>
> (a) Trở kháng đặc tính:
>
> $$Z_0 = \sqrt{\frac{0.6290\angle 87.27^\circ}{1.2566\times 10^{-4}\angle 90^\circ}} = 70.75\angle -1.367^\circ\ \Omega$$
>
> (b) Hằng số truyền:
>
> $$\gamma = \sqrt{(0.6290\angle 87.27^\circ)(1.2566\times 10^{-4}\angle 90^\circ)} = 8.891\times 10^{-3}\angle 88.63^\circ = 2.121\times 10^{-4} + j8.888\times 10^{-3}\ \text{m}^{-1}$$
>
> (c) Vận tốc pha:
>
> $$u = \frac{\omega}{\beta} = \frac{2000\pi}{8.888\times 10^{-3}} = 7.069\times 10^5\ \text{m/s}$$
>
> Khớp đáp số sách.


### Bài 11.5: Đường dây có tổn hao nối nguồn và tải (Ví dụ 11.3)

#### Đề bài

Một đường dây dài $\ell = 2$ m làm việc ở $\omega = 10^6$ rad/s có $\alpha = 8$ dB/m, $\beta = 1$ rad/m, $Z_0 = 60 + j40\ \Omega$. Đầu phát có $V_g = 10\angle 0^\circ$ V, $Z_g = 40\ \Omega$; tải là $Z_L = 20 + j50\ \Omega$. Hãy tìm (a) trở kháng vào $Z_{in}$, (b) dòng đầu vào $I_0$, (c) dòng điện tại điểm giữa đường dây $I_s(\ell/2)$. (Ví dụ 11.3, trang 490)

> **Question #1: Đổi $\alpha$ sang Np/m và tính $Z_{in}$**
>
> Đổi $\alpha = 8$ dB/m sang Np/m rồi áp dụng công thức trở kháng vào tổng quát $Z_{in} = Z_0\dfrac{Z_L + Z_0\tanh\gamma\ell}{Z_0 + Z_L\tanh\gamma\ell}$.

> **Answer #1: Đổi $\alpha$ sang Np/m và tính $Z_{in}$**
>
> $$\alpha = \frac{8}{8.686} = 0.921\ \text{Np/m} \implies \gamma\ell = (0.921 + j1)(2) = 1.842 + j2$$
>
> Tính $\tanh(1.842 + j2) = 1.033\angle -2.35^\circ$ (gần $1$ vì đường dây khá suy hao). Thay vào công thức:
>
> $$Z_{in} = (60 + j40)\frac{(20 + j50) + (60 + j40)\tanh\gamma\ell}{(60 + j40) + (20 + j50)\tanh\gamma\ell} = 60.25 + j38.79\ \Omega$$
>
> (Gần bằng $Z_0 = 60 + j40\ \Omega$ vì sóng phản xạ bị suy hao mạnh.)

> **Question #2: Tính $I_0$ và $I_s(\ell/2)$**
>
> Dùng $I_0 = V_g/(Z_g + Z_{in})$, tách $V_0^+, V_0^-$ và thay $z = \ell/2 = 1$ m.

> **Answer #2: Tính $I_0$ và $I_s(\ell/2)$**
>
> $$I_0 = \frac{10\angle 0^\circ}{40 + (60.25 + j38.79)} = \frac{10}{100.25 + j38.79} = 93.03\angle -21.15^\circ\ \text{mA}$$
>
> $$V_0 = I_0 Z_{in} = 6.668\angle 11.62^\circ\ \text{V}$$
>
> $$V_0^+ = \frac{1}{2}(V_0 + Z_0 I_0) = 6.687\angle 12.08^\circ\ \text{V}, \qquad V_0^- = \frac{1}{2}(V_0 - Z_0 I_0) = 0.0568\angle 262.1^\circ\ \text{V}$$
>
> Tại $z = \ell/2 = 1$ m:
>
> $$I_s(1) = \frac{V_0^+ e^{-\gamma} - V_0^- e^{\gamma}}{Z_0} = 34.92\angle 280.9^\circ\ \text{mA}$$
>
> (Sách làm tròn trung gian được $35.10\angle 281^\circ$ mA.)


### Bài 11.6: Đường dây 40 m phối hợp tải (Bài tập 11.3)

#### Đề bài

Một đường dây dài $40$ m nối nguồn $V_g = 15\angle 0^\circ\ \text{V}_{\text{rms}}$ được phối hợp hoàn toàn với tải ($Z_L = Z_0 = 30 + j60\ \Omega$, và $Z_g = Z_0$). Biết điện áp trên tải là $V_L = 5\angle -48^\circ\ \text{V}_{\text{rms}}$. Hãy tìm (a) $Z_{in}$, (b) $I_{in}$, (c) $\gamma = \alpha + j\beta$. (Bài tập 11.3, trang 492)

> **Question #1: Tính $Z_{in}$, $I_{in}$ và $\gamma = \alpha + j\beta$**
>
> Vì đường dây phối hợp cả nguồn lẫn tải ($Z_g = Z_{in} = Z_L = Z_0$), dùng phân áp tại đầu vào và $V_L = V_{in} e^{-\gamma\ell}$.

> **Answer #1: Tính $Z_{in}$, $I_{in}$ và $\gamma = \alpha + j\beta$**
>
> *(Lưu ý: Hình 11.9 trang 492 không ghi giá trị $Z_g$; đáp số sách $V_{in} = 7.5\angle 0^\circ$ ứng với $Z_g = Z_0$.)*
>
> - (a) Phối hợp tải $\Rightarrow Z_{in} = Z_0 = 30 + j60\ \Omega$.
> - (b) Phân áp: $V_{in} = \dfrac{Z_0}{Z_0 + Z_0}V_g = 7.5\angle 0^\circ\ \text{V}_{\text{rms}}$, nên:
>
> $$I_{in} = \frac{V_{in}}{Z_{in}} = \frac{7.5\angle 0^\circ}{30 + j60} = 0.112\angle -63.43^\circ\ \text{A}_{\text{rms}}$$
>
> - (c) Vì không có sóng phản xạ: $V_L = V_{in} e^{-\gamma\ell} \implies e^{-\gamma(40)} = \dfrac{5\angle -48^\circ}{7.5\angle 0^\circ} = \dfrac{2}{3}\angle -48^\circ$:
>
> $$\alpha = \frac{\ln(7.5/5)}{40} = 0.0101\ \text{Np/m}$$
>
> $$\beta = \frac{48^\circ \times \pi/180^\circ}{40} = 0.02094\ \text{rad/m} \quad (\text{nếu dịch pha là } 48^\circ)$$
>
> *Lưu ý*: Đáp số sách in $\beta = 0.2094\ \text{m}^{-1}$ (gấp 10 lần — tương ứng góc trễ $480^\circ \equiv 120^\circ$, không phải $-48^\circ$).


### Bài 11.7: Đọc $\Gamma$, $s$ và $Z_{in}$ trên đồ thị Smith (Ví dụ 11.4)

#### Đề bài

Một đường dây không tổn hao dài $30$ m, $Z_0 = 50\ \Omega$, làm việc ở $f = 2$ MHz nối tải $Z_L = 60 + j40\ \Omega$. Biết vận tốc sóng $u = 0.6c$. Dùng đồ thị Smith (và kiểm chứng giải tích) tìm (a) hệ số phản xạ $\Gamma$, (b) tỉ số sóng đứng $s$, (c) trở kháng vào $Z_{in}$. (Ví dụ 11.4, trang 499)

> **Question #1: Xác định $z_L$, $\Gamma$ và $s$ trên đồ thị Smith**
>
> Chuẩn hóa $z_L = Z_L/Z_0$, biểu diễn lên đồ thị Smith và đọc $\Gamma$, $s$ cùng sơ đồ tròn tối thiểu.

> **Answer #1: Xác định $z_L$, $\Gamma$ và $s$ trên đồ thị Smith**
>
> $$z_L = \frac{60 + j40}{50} = 1.2 + j0.8$$
>
> - Giải tích: $\Gamma_L = \dfrac{z_L - 1}{z_L + 1} = \dfrac{0.2 + j0.8}{2.2 + j0.8} = 0.3523\angle 55.98^\circ$ (đồ thị Smith: $0.3516\angle 56^\circ$).
> - Tỉ số sóng đứng: $s = \dfrac{1 + 0.3523}{1 - 0.3523} = 2.088$ (đồ thị Smith: $2.1$).
>
> > <svg xmlns="http://www.w3.org/2000/svg" viewBox="-16 0 336 260" width="336" height="260" role="img" aria-label="Smith chart Ví dụ 11.4">
>   <g stroke="currentColor" fill="none" font-family="sans-serif" font-size="10">
>     <circle cx="140" cy="128" r="100" stroke-width="1.5"/>
>     <line x1="40" y1="128" x2="240" y2="128" stroke-width="0.8" stroke-opacity="0.6"/>
>     <line x1="140" y1="28" x2="140" y2="228" stroke-width="0.6" stroke-opacity="0.25" stroke-dasharray="3 3"/>
>     <circle cx="190.0" cy="128" r="50.0" stroke-width="1.1" stroke-opacity="0.75"/>
>     <text x="143.0" y="140.0" fill="currentColor" stroke="none" font-size="9" text-anchor="start">r=1</text>
>     <circle cx="140" cy="128" r="35.2" stroke-width="1.3" stroke-dasharray="5 3"/>
>     <text x="178.2" y="123.0" fill="currentColor" stroke="none" font-size="9" text-anchor="start">s=2.09</text>
>     <line x1="140" y1="128" x2="159.7" y2="98.8" stroke-width="0.9" stroke-opacity="0.75" stroke-dasharray="3 2"/>
>     <line x1="140" y1="128" x2="104.9" y2="125.5" stroke-width="0.9" stroke-opacity="0.75" stroke-dasharray="3 2"/>
>     <circle cx="159.7" cy="98.8" r="3" fill="currentColor" stroke="none"/>
>     <text x="164.7" y="94.8" fill="currentColor" stroke="none" font-size="9" text-anchor="start">z_L (1.2+j0.8)</text>
>     <circle cx="104.9" cy="125.5" r="3" fill="currentColor" stroke="none"/>
>     <text x="99.9" y="138.5" fill="currentColor" stroke="none" font-size="9" text-anchor="end">z_in (0.48+j0.03)</text>
>     <path d="M 164.7 91.3 A 44.2 44.2 0 1 1 95.9 124.9" stroke-width="1.2"/>
>     <text x="158.0" y="176.0" fill="currentColor" stroke="none" font-size="9" text-anchor="middle">240° WTG</text>
>     <text x="36.0" y="132.0" fill="currentColor" stroke="none" font-size="8" text-anchor="end">V_min</text>
>     <text x="244.0" y="132.0" fill="currentColor" stroke="none" font-size="8" text-anchor="start">V_max</text>
>     <text x="140.0" y="22.0" fill="currentColor" stroke="none" font-size="9" text-anchor="middle">Ví dụ 11.4: Γ=0.352∠56°</text>
>   </g>
> </svg>

> **Question #2: Tìm $Z_{in}$ ở cách tải $\ell = 30$ m**
>
> Tính $\ell/\lambda$ và góc quay $2\beta\ell$ theo chiều kim đồng hồ (WTG) trên vòng tròn $s = 2.09$.

> **Answer #2: Tìm $Z_{in}$ ở cách tải $\ell = 30$ m**
>
> $$\lambda = \frac{u}{f} = \frac{0.6(3\times 10^8)}{2\times 10^6} = 90\ \text{m} \implies \frac{\ell}{\lambda} = \frac{30}{90} = \frac{1}{3}$$
>
> Góc quay về nguồn (WTG, theo chiều kim đồng hồ): $2\beta\ell = 2(360^\circ)(1/3) = 240^\circ$.
>
> Từ $56^\circ$ quay $240^\circ$ WTG $\Rightarrow 56^\circ - 240^\circ = -184^\circ \equiv 176^\circ$.
>
> $$\Gamma_{in} = 0.3523\angle -184^\circ \implies z_{in} = \frac{1 + \Gamma_{in}}{1 - \Gamma_{in}} = 0.479 + j0.027$$
>
> $$Z_{in} = 50 z_{in} = 23.97 + j1.35\ \Omega = 24.01\angle 3.22^\circ\ \Omega$$
>
> (Đọc từ đồ thị Smith trong sách: $23.5 + j1.75\ \Omega$.)


### Bài 11.8: Tìm $Z_L$, $Z_{in}$ và vị trí $V_{\min}$ từ $s$ và $\theta_\Gamma$ (Bài tập 11.4)

#### Đề bài

Một đường dây không tổn hao có $Z_0 = 70\ \Omega$, tỉ số sóng đứng $s = 1.6$ và $\theta_\Gamma = 300^\circ$. Nếu đường dây dài $0.6\lambda$, hãy tìm (a) $\Gamma$, $Z_L$ và $Z_{in}$, (b) khoảng cách từ tải đến vị trí $V_{\min}$ đầu tiên. (Bài tập 11.4, trang 501)

> **Question #1: Tìm $\Gamma$, $Z_L$, $Z_{in}$ và khoảng cách tới $V_{\min}$ đầu tiên**
>
> Từ $s = 1.6$ tính $|\Gamma|$, vẽ điểm $z_L$ tại $300^\circ$, quay WTG $0.6\lambda$ tìm $z_{in}$ và quay tới $180^\circ$ tìm $V_{\min}$.

> **Answer #1: Tìm $\Gamma$, $Z_L$, $Z_{in}$ và khoảng cách tới $V_{\min}$ đầu tiên**
>
> $$|\Gamma| = \frac{s - 1}{s + 1} = \frac{0.6}{2.6} = 0.2308 \implies \Gamma_L = 0.2308\angle 300^\circ$$
>
> - $z_L = \dfrac{1 + \Gamma_L}{1 - \Gamma_L} = 1.151 - j0.486 \implies Z_L = 70 z_L = 80.58 - j34.02\ \Omega$ (sách: $80.5 - j33.6\ \Omega$).
> - Với $\ell = 0.6\lambda = 0.5\lambda + 0.1\lambda$, bỏ qua 1 vòng đầy đủ ($0.5\lambda$), quay thêm $0.1\lambda \leftrightarrow 72^\circ$ WTG: từ $300^\circ \to 228^\circ$:
>
> $$Z_{in} = 70\frac{1 + 0.2308\angle 228^\circ}{1 - 0.2308\angle 228^\circ} = 48.65 - j17.63\ \Omega \quad (\text{sách: } 47.6 - j17.5\ \Omega)$$
>
> - Từ $z_L$ ($300^\circ$) quay WTG đến $V_{\min}$ ($180^\circ$) hết $\Delta\theta = 120^\circ$:
>
> $$\ell_{\min} = \frac{120^\circ}{720^\circ}\lambda = \frac{\lambda}{6}$$
>
> > <svg xmlns="http://www.w3.org/2000/svg" viewBox="-16 0 336 260" width="336" height="260" role="img" aria-label="Smith chart Bài tập 11.4">
>   <g stroke="currentColor" fill="none" font-family="sans-serif" font-size="10">
>     <circle cx="140" cy="128" r="100" stroke-width="1.5"/>
>     <line x1="40" y1="128" x2="240" y2="128" stroke-width="0.8" stroke-opacity="0.6"/>
>     <line x1="140" y1="28" x2="140" y2="228" stroke-width="0.6" stroke-opacity="0.25" stroke-dasharray="3 3"/>
>     <circle cx="190.0" cy="128" r="50.0" stroke-width="1.1" stroke-opacity="0.75"/>
>     <text x="143.0" y="140.0" fill="currentColor" stroke="none" font-size="9" text-anchor="start">r=1</text>
>     <circle cx="140" cy="128" r="23.1" stroke-width="1.3" stroke-dasharray="5 3"/>
>     <text x="166.1" y="123.0" fill="currentColor" stroke="none" font-size="9" text-anchor="start">s=1.6</text>
>     <line x1="140" y1="128" x2="151.5" y2="148.0" stroke-width="0.9" stroke-opacity="0.75" stroke-dasharray="3 2"/>
>     <line x1="140" y1="128" x2="124.6" y2="145.1" stroke-width="0.9" stroke-opacity="0.75" stroke-dasharray="3 2"/>
>     <circle cx="151.5" cy="148.0" r="3" fill="currentColor" stroke="none"/>
>     <text x="156.5" y="158.0" fill="currentColor" stroke="none" font-size="9" text-anchor="start">z_L (300°)</text>
>     <circle cx="124.6" cy="145.1" r="3" fill="currentColor" stroke="none"/>
>     <text x="120.6" y="158.1" fill="currentColor" stroke="none" font-size="9" text-anchor="end">z_in (228°)</text>
>     <circle cx="116.9" cy="128.0" r="3" fill="none" stroke-width="1.4"/>
>     <text x="112.9" y="122.0" fill="currentColor" stroke="none" font-size="8" text-anchor="end">V_min (180°)</text>
>     <path d="M 157.5 158.4 A 35.1 35.1 0 0 1 104.9 128.0" stroke-width="1.1"/>
>     <text x="122.0" y="172.0" fill="currentColor" stroke="none" font-size="8" text-anchor="middle">120° = λ/6</text>
>     <text x="140.0" y="22.0" fill="currentColor" stroke="none" font-size="9" text-anchor="middle">Bài tập 11.4: s=1.6, θ_Γ=300°</text>
>   </g>
> </svg>


### Bài 11.9: Phân tích đầy đủ đường dây $75\ \Omega$ trên đồ thị Smith (Ví dụ 11.5)

#### Đề bài

Một tải $Z_L = 100 + j150\ \Omega$ nối vào đường dây không tổn hao $Z_0 = 75\ \Omega$. Hãy tìm (a) $\Gamma$, (b) $s$, (c) dẫn nạp tải $Y_L$, (d) $Z_{in}$ tại vị trí cách tải $0.4\lambda$, (e) vị trí các $V_{\max}$ và $V_{\min}$ nếu đường dây dài $0.6\lambda$, (f) $Z_{in}$ tại đầu phát ($\ell = 0.6\lambda$). (Ví dụ 11.5, trang 501)

> **Question #1: Tìm $\Gamma$, $s$ và $Y_L$**
>
> Chuẩn hóa $z_L = Z_L/Z_0$, biểu diễn trên vòng SWR và lấy đối xứng $180^\circ$ tìm $y_L$.

> **Answer #1: Tìm $\Gamma$, $s$ và $Y_L$**
>
> $$z_L = \frac{100 + j150}{75} = 1.333 + j2.000$$
>
> - (a) $\Gamma_L = \dfrac{z_L - 1}{z_L + 1} = 0.6598\angle 39.94^\circ$ (đồ thị Smith sách: $0.659\angle 40^\circ$).
> - (b) $s = \dfrac{1 + 0.6598}{1 - 0.6598} = 4.878$ (sách: $4.82$).
> - (c) Dẫn nạp (điểm đối xứng qua tâm, $39.94^\circ + 180^\circ = 219.94^\circ$):
>
> $$y_L = \frac{1}{z_L} = 0.2308 - j0.3462 \implies Y_L = \frac{y_L}{75} = 3.08 - j4.62\ \text{mS}$$
>
> > <svg xmlns="http://www.w3.org/2000/svg" viewBox="-16 0 336 260" width="336" height="260" role="img" aria-label="Smith chart Ví dụ 11.5">
>   <g stroke="currentColor" fill="none" font-family="sans-serif" font-size="10">
>     <circle cx="140" cy="128" r="100" stroke-width="1.5"/>
>     <line x1="40" y1="128" x2="240" y2="128" stroke-width="0.8" stroke-opacity="0.6"/>
>     <line x1="140" y1="28" x2="140" y2="228" stroke-width="0.6" stroke-opacity="0.25" stroke-dasharray="3 3"/>
>     <circle cx="190.0" cy="128" r="50.0" stroke-width="1.1" stroke-opacity="0.65"/>
>     <text x="143.0" y="140.0" fill="currentColor" stroke="none" font-size="9" text-anchor="start">r=1</text>
>     <circle cx="140" cy="128" r="66.0" stroke-width="1.3" stroke-dasharray="5 3"/>
>     <text x="209.0" y="123.0" fill="currentColor" stroke="none" font-size="9" text-anchor="start">s=4.88</text>
>     <line x1="140" y1="128" x2="190.6" y2="85.6" stroke-width="0.9" stroke-opacity="0.75" stroke-dasharray="3 2"/>
>     <line x1="140" y1="128" x2="89.4" y2="170.4" stroke-width="0.9" stroke-opacity="0.75" stroke-dasharray="3 2"/>
>     <line x1="140" y1="128" x2="115.4" y2="66.8" stroke-width="0.9" stroke-opacity="0.75" stroke-dasharray="3 2"/>
>     <line x1="140" y1="128" x2="195.9" y2="163.0" stroke-width="0.9" stroke-opacity="0.75" stroke-dasharray="3 2"/>
>     <circle cx="190.6" cy="85.6" r="3" fill="currentColor" stroke="none"/>
>     <text x="195.6" y="81.6" fill="currentColor" stroke="none" font-size="9" text-anchor="start">z_L (40°)</text>
>     <circle cx="89.4" cy="170.4" r="3" fill="none" stroke-width="1.4"/>
>     <text x="84.4" y="182.4" fill="currentColor" stroke="none" font-size="9" text-anchor="end">y_L (220°)</text>
>     <circle cx="115.4" cy="66.8" r="3" fill="currentColor" stroke="none"/>
>     <text x="111.4" y="60.8" fill="currentColor" stroke="none" font-size="8" text-anchor="end">z(0.4λ, 112°)</text>
>     <circle cx="195.9" cy="163.0" r="3" fill="currentColor" stroke="none"/>
>     <text x="199.9" y="175.0" fill="currentColor" stroke="none" font-size="8" text-anchor="start">z(0.6λ, 328°)</text>
>     <text x="209.0" y="140.0" fill="currentColor" stroke="none" font-size="8" text-anchor="start">V_max</text>
>     <text x="71.0" y="123.0" fill="currentColor" stroke="none" font-size="8" text-anchor="end">V_min</text>
>     <text x="140.0" y="22.0" fill="currentColor" stroke="none" font-size="9" text-anchor="middle">Ví dụ 11.5: z_L=1.33+j2, s=4.88</text>
>   </g>
> </svg>

> **Question #2: Tìm $Z_{in}(0.4\lambda)$, các vị trí $V_{\max}, V_{\min}$ và $Z_{in}(0.6\lambda)$**
>
> Quay WTG góc $288^\circ$ (cho $0.4\lambda$) và $432^\circ \equiv 72^\circ$ (cho $0.6\lambda$) trên vòng tròn $s = 4.88$.

> **Answer #2: Tìm $Z_{in}(0.4\lambda)$, các vị trí $V_{\max}, V_{\min}$ và $Z_{in}(0.6\lambda)$**
>
> - (d) Tại $\ell = 0.4\lambda$: quay $288^\circ$ WTG từ $39.94^\circ \to 111.94^\circ$:
>
> $$Z_{in}(0.4\lambda) = 21.96 + j47.61\ \Omega = 52.43\angle 65.23^\circ\ \Omega$$
>
> *(Sách ghi $21.9 + j47.6\ \Omega$ đúng phần thực/ảo, nhưng in nhầm mô-đun `54.41` thay vì `52.4`.)*
>
> - (e) Trong đoạn $0 \le \ell \le 0.6\lambda$:
>   - $V_{\max}$ thứ nhất ($\theta_\Gamma = 0^\circ$): quay $40^\circ$ WTG $\Rightarrow \ell_1 = \dfrac{40}{720}\lambda = 0.0555\lambda$.
>   - $V_{\max}$ thứ hai: $\ell_2 = 0.0555\lambda + 0.5\lambda = 0.5555\lambda$.
>   - $V_{\min}$ ($\theta_\Gamma = 180^\circ$): $\ell_{\min} = 0.0555\lambda + 0.25\lambda = 0.3055\lambda$ (chỉ có 1 cực tiểu).
> - (f) Tại $\ell = 0.6\lambda$: quay $72^\circ$ WTG từ $39.94^\circ \to 327.94^\circ$:
>
> $$Z_{in}(0.6\lambda) = 133.6 - j165.7\ \Omega \quad (\text{đồ thị Smith sách: } 135 - j165\ \Omega)$$


### Bài 11.10: Tìm khoảng cách $\ell$ khi biết $Z_L$ và $Z_{in}$ (Bài tập 11.5)

#### Đề bài

Một đường dây không tổn hao $60\ \Omega$ nối tải $Z_L = 60 + j60\ \Omega$. (a) Không dùng đồ thị Smith, tìm $\Gamma$, $s$ và khoảng cách $\ell$ (theo $\lambda$) sao cho $Z_{in} = 120 - j60\ \Omega$. (b) Kiểm chứng bằng đồ thị Smith và tìm $Z_{\max}$, $Z_{\min}$, vị trí $V_{\max}$ đầu tiên tính từ tải. (Bài tập 11.5, trang 504)

> **Question #1: Tính $\Gamma$, $s$, $\ell$, $Z_{\max}$, $Z_{\min}$ và $V_{\max}$ đầu tiên**
>
> So sánh góc pha của $\Gamma_L$ và $\Gamma_{in}$ trên vòng tròn $s = 2.62$ để suy ra $\ell$.

> **Answer #1: Tính $\Gamma$, $s$, $\ell$, $Z_{\max}$, $Z_{\min}$ và $V_{\max}$ đầu tiên**
>
> $$z_L = 1 + j1 \implies \Gamma_L = \frac{j1}{2 + j1} = 0.4472\angle 63.43^\circ$$
>
> $$s = \frac{1 + 0.4472}{1 - 0.4472} = 2.618$$
>
> Với $z_{in} = 2 - j1$: $\Gamma_{in} = \dfrac{1 - j1}{3 - j1} = 0.4472\angle -26.57^\circ$. Góc quay WTG từ $z_L$ đến $z_{in}$:
>
> $$\Delta\theta = 63.43^\circ - (-26.57^\circ) = 90^\circ \implies \ell = \frac{90^\circ + 360^\circ n}{720^\circ}\lambda = \frac{\lambda}{8}(1 + 4n)\quad (n = 0, 1, 2, \dots)$$
>
> Các đại lượng cực trị:
>
> $$Z_{\max} = sZ_0 = 2.618 \times 60 = 157.1\ \Omega, \qquad Z_{\min} = \frac{Z_0}{s} = \frac{60}{2.618} = 22.92\ \Omega$$
>
> Vị trí $V_{\max}$ đầu tiên ($\theta_\Gamma = 0^\circ$): $\ell_{\max} = \dfrac{63.43^\circ}{720^\circ}\lambda = 0.0881\lambda$ (đồ thị Smith sách đọc $62^\circ \Rightarrow 0.0861\lambda$).
>
> > <svg xmlns="http://www.w3.org/2000/svg" viewBox="-16 0 342 260" width="342" height="260" role="img" aria-label="Smith chart Bài tập 11.5">
>   <g stroke="currentColor" fill="none" font-family="sans-serif" font-size="10">
>     <circle cx="140" cy="128" r="100" stroke-width="1.5"/>
>     <line x1="40" y1="128" x2="240" y2="128" stroke-width="0.8" stroke-opacity="0.6"/>
>     <line x1="140" y1="28" x2="140" y2="228" stroke-width="0.6" stroke-opacity="0.25" stroke-dasharray="3 3"/>
>     <circle cx="190.0" cy="128" r="50.0" stroke-width="1.1" stroke-opacity="0.85"/>
>     <text x="143.0" y="140.0" fill="currentColor" stroke="none" font-size="9" text-anchor="start">r=1</text>
>     <circle cx="140" cy="128" r="44.7" stroke-width="1.3" stroke-dasharray="5 3"/>
>     <text x="187.7" y="123.0" fill="currentColor" stroke="none" font-size="9" text-anchor="start">s=2.62</text>
>     <line x1="140" y1="128" x2="160.0" y2="88.0" stroke-width="0.9" stroke-opacity="0.75" stroke-dasharray="3 2"/>
>     <line x1="140" y1="128" x2="180.0" y2="148.0" stroke-width="0.9" stroke-opacity="0.75" stroke-dasharray="3 2"/>
>     <circle cx="160.0" cy="88.0" r="3" fill="currentColor" stroke="none"/>
>     <text x="165.0" y="84.0" fill="currentColor" stroke="none" font-size="9" text-anchor="start">z_L=1+j (63.4°)</text>
>     <circle cx="180.0" cy="148.0" r="3" fill="currentColor" stroke="none"/>
>     <text x="185.0" y="158.0" fill="currentColor" stroke="none" font-size="9" text-anchor="start">z_in=2-j (-26.6°)</text>
>     <path d="M 164.0 80.0 A 53.7 53.7 0 0 1 188.0 152.0" stroke-width="1.2"/>
>     <text x="204.0" y="110.0" fill="currentColor" stroke="none" font-size="8" text-anchor="start">90° (λ/8)</text>
>     <text x="187.7" y="140.0" fill="currentColor" stroke="none" font-size="8" text-anchor="start">V_max</text>
>     <text x="140.0" y="22.0" fill="currentColor" stroke="none" font-size="9" text-anchor="middle">Bài tập 11.5: z_L=1+j, z_in=2-j</text>
>   </g>
> </svg>


### Bài 11.11: Đo trở kháng tải bằng đường dây có khe (Ví dụ 11.6)

#### Đề bài

Một đường dây không khí có khe ($Z_0 = 50\ \Omega$) được nối với một tải $Z_L$ ở vị trí $24$ cm. Đo được $s = 2$ và các cực tiểu $V_{\min}$ nằm tại $11$ cm, $19$ cm, ... Khi thay tải bằng ngắn mạch, các $V_{\min}$ dịch sang $16$ cm, $24$ cm, ... Hãy xác định $Z_L$. (Ví dụ 11.6, trang 509)

> **Question #1: Xác định bước sóng $\lambda$, tần số và $Z_L$**
>
> Từ khoảng cách giữa hai $V_{\min}$ tìm $\lambda$, xác định hướng và độ dịch của $V_{\min}$, rồi quay từ điểm $V_{\min}$ ($180^\circ$) trên đồ thị Smith.

> **Answer #1: Xác định bước sóng $\lambda$, tần số và $Z_L$**
>
> $$\frac{\lambda}{2} = 19 - 11 = 8\ \text{cm} \implies \lambda = 16\ \text{cm}, \qquad f = \frac{c}{\lambda} = 1.875\ \text{GHz}$$
>
> So với mốc ngắn mạch $24$ cm, cực tiểu khi có tải ở $19$ cm nằm **về phía nguồn** một đoạn:
>
> $$\ell = 24 - 19 = 5\ \text{cm} = \frac{5}{16}\lambda = 0.3125\lambda \leftrightarrow 225^\circ$$
>
> Từ điểm $V_{\min}$ ($180^\circ$) quay **$225^\circ$ ngược chiều kim đồng hồ (WTL)** $\Rightarrow 180^\circ + 225^\circ = 405^\circ \equiv 45^\circ$:
>
> $$\Gamma_L = \frac{1}{3}\angle 45^\circ \implies z_L = \frac{1 + \Gamma_L}{1 - \Gamma_L} = 1.390 + j0.737 \implies Z_L = 69.5 + j36.9\ \Omega$$
>
> (Đọc đồ thị Smith sách: $z_L = 1.4 + j0.75 \implies Z_L = 70 + j37.5\ \Omega$.)
>
> > <svg xmlns="http://www.w3.org/2000/svg" viewBox="-16 0 336 260" width="336" height="260" role="img" aria-label="Smith chart Ví dụ 11.6">
>   <g stroke="currentColor" fill="none" font-family="sans-serif" font-size="10">
>     <circle cx="140" cy="128" r="100" stroke-width="1.5"/>
>     <line x1="40" y1="128" x2="240" y2="128" stroke-width="0.8" stroke-opacity="0.6"/>
>     <line x1="140" y1="28" x2="140" y2="228" stroke-width="0.6" stroke-opacity="0.25" stroke-dasharray="3 3"/>
>     <circle cx="190.0" cy="128" r="50.0" stroke-width="1.1" stroke-opacity="0.75"/>
>     <text x="143.0" y="140.0" fill="currentColor" stroke="none" font-size="9" text-anchor="start">r=1</text>
>     <circle cx="140" cy="128" r="33.3" stroke-width="1.3" stroke-dasharray="5 3"/>
>     <text x="176.3" y="123.0" fill="currentColor" stroke="none" font-size="9" text-anchor="start">s=2</text>
>     <line x1="140" y1="128" x2="163.6" y2="104.4" stroke-width="0.9" stroke-opacity="0.75" stroke-dasharray="3 2"/>
>     <circle cx="106.7" cy="128.0" r="3" fill="none" stroke-width="1.4"/>
>     <text x="102.7" y="122.0" fill="currentColor" stroke="none" font-size="9" text-anchor="end">V_min (180°)</text>
>     <circle cx="163.6" cy="104.4" r="3" fill="currentColor" stroke="none"/>
>     <text x="168.6" y="100.4" fill="currentColor" stroke="none" font-size="9" text-anchor="start">z_L (45°)</text>
>     <path d="M 94.7 128.0 A 45.3 45.3 0 1 0 172.1 95.9" stroke-width="1.2"/>
>     <text x="140.0" y="186.0" fill="currentColor" stroke="none" font-size="9" text-anchor="middle">225° WTL (0.3125λ)</text>
>     <text x="140.0" y="22.0" fill="currentColor" stroke="none" font-size="9" text-anchor="middle">Ví dụ 11.6: Slotted line, s=2</text>
>   </g>
> </svg>


### Bài 11.12: Đo trở kháng tải bằng cực đại $V_{\max}$ (Bài tập 11.6)

#### Đề bài

Một đường dây có khe ($Z_0 = 50\ \Omega$) được dùng để đo tải chưa biết. Khi mắc tải: $s = 1.8$, các $V_{\max}$ ở $23$ cm, $33.5$ cm, ... Khi thay tải bằng ngắn mạch: các $V_{\max}$ ở $25$ cm, $37.5$ cm, ... Hãy xác định $Z_L$. (Bài tập 11.6, trang 510)

> **Question #1: Phân tích dữ kiện và kiểm tra đáp số**
>
> Đánh giá tính nhất quán của các vị trí $V_{\max}$ và quy đổi đáp số sách sang dạng chuẩn hóa $z_L, \Gamma_L$.

> **Answer #1: Phân tích dữ kiện và kiểm tra đáp số**
>
> *Lưu ý về dữ kiện*: Đề sách có hai điểm chưa nhất quán:
> - Khoảng cách giữa hai $V_{\max}$ khi có tải là $33.5 - 23 = 10.5$ cm, trong khi lúc ngắn mạch là $37.5 - 25 = 12.5$ cm (hai giá trị $\lambda/2$ phải bằng nhau!).
> - Nếu lấy mốc ngắn mạch tại $V_{\max}$ ($0^\circ$) và dịch $2$ cm về phía nguồn (CCW từ $0^\circ$) với $\lambda/2 = 10.5$ cm ($\Delta\theta = 68.6^\circ$), ta được $\Gamma_L = 0.2857\angle 68.6^\circ \implies Z_L = 52.6 + j30.5\ \Omega$ (hoặc CW $-68.6^\circ \implies 52.6 - j30.5\ \Omega$).
> - Đáp số sách là $Z_L = 32.5 - j17.5\ \Omega$, ứng với $z_L = 0.65 - j0.35$ và $\Gamma_L = 0.293\angle 237^\circ$ ($s = 1.83$) — tức nằm gần **`V_min` (`180°`)**, tương ứng khi lấy mốc ngắn mạch là **`V_min`**.


### Bài 11.13: Phối hợp trở kháng bằng stub ngắn mạch đơn (Ví dụ 11.7)

#### Đề bài

Một đường dây không tổn hao $Z_0 = 100\ \Omega$ nối tải $Z_L = 40 + j30\ \Omega$. Hãy thiết kế bộ phối hợp dùng một đoạn dây chêm ngắn mạch (shunt shorted stub) mắc song song để triệt tiêu sóng phản xạ trên đường dây chính. Xác định vị trí đặt stub $\ell$, chiều dài stub $d$, dẫn nạp vào $Y_s$ của stub và $s$ trên từng đoạn. (Ví dụ 11.7, trang 510)

> **Question #1: Xác định $y_L$ và hai giao điểm $A, B$ với vòng tròn $g = 1$**
>
> Dùng đồ thị dẫn nạp Smith: tìm $z_L$, $y_L$, vòng tròn SWR và tọa độ hai giao điểm $A, B$ với $g = 1$.

> **Answer #1: Xác định $y_L$ và hai giao điểm $A, B$ với vòng tròn $g = 1$**
>
> $$z_L = \frac{40 + j30}{100} = 0.4 + j0.3 \implies y_L = \frac{1}{z_L} = 1.6 - j1.2$$
>
> Trên đồ thị dẫn nạp ($\Gamma_y = \frac{y_L - 1}{y_L + 1}$): $|\Gamma| = 0.4685$, góc $\theta_{yL} = 321.34^\circ$, tỉ số sóng đứng $s = 2.763$.
>
> Giao điểm của vòng tròn $s = 2.76$ với vòng tròn $g = 1$ (phần thực bằng 1):
>
> - Điểm $A$: $y_A = 1 + j1.06$ (góc $62.06^\circ$).
> - Điểm $B$: $y_B = 1 - j1.06$ (góc $297.94^\circ$).
>
> > <svg xmlns="http://www.w3.org/2000/svg" viewBox="-16 0 342 260" width="342" height="260" role="img" aria-label="Smith chart Ví dụ 11.7">
>   <g stroke="currentColor" fill="none" font-family="sans-serif" font-size="10">
>     <circle cx="140" cy="128" r="100" stroke-width="1.5"/>
>     <line x1="40" y1="128" x2="240" y2="128" stroke-width="0.8" stroke-opacity="0.6"/>
>     <line x1="140" y1="28" x2="140" y2="228" stroke-width="0.6" stroke-opacity="0.25" stroke-dasharray="3 3"/>
>     <circle cx="190.0" cy="128" r="50.0" stroke-width="1.3" stroke-opacity="0.9"/>
>     <text x="143.0" y="140.0" fill="currentColor" stroke="none" font-size="9" text-anchor="start">g=1</text>
>     <circle cx="140" cy="128" r="46.9" stroke-width="1.3" stroke-dasharray="5 3"/>
>     <text x="189.9" y="123.0" fill="currentColor" stroke="none" font-size="9" text-anchor="start">s=2.76</text>
>     <line x1="140" y1="128" x2="176.6" y2="157.3" stroke-width="0.9" stroke-opacity="0.75" stroke-dasharray="3 2"/>
>     <line x1="140" y1="128" x2="162.0" y2="86.6" stroke-width="0.9" stroke-opacity="0.75" stroke-dasharray="3 2"/>
>     <line x1="140" y1="128" x2="162.0" y2="169.4" stroke-width="0.9" stroke-opacity="0.75" stroke-dasharray="3 2"/>
>     <circle cx="176.6" cy="157.3" r="3" fill="currentColor" stroke="none"/>
>     <text x="181.6" y="168.3" fill="currentColor" stroke="none" font-size="8" text-anchor="start">y_L (321°)</text>
>     <circle cx="162.0" cy="86.6" r="3" fill="currentColor" stroke="none"/>
>     <text x="166.0" y="80.6" fill="currentColor" stroke="none" font-size="8" text-anchor="start">A (1+j1.06)</text>
>     <circle cx="162.0" cy="169.4" r="3" fill="currentColor" stroke="none"/>
>     <text x="166.0" y="181.4" fill="currentColor" stroke="none" font-size="8" text-anchor="start">B (1-j1.06)</text>
>     <circle cx="240.0" cy="128.0" r="3" fill="none" stroke-width="1.4"/>
>     <text x="243.0" y="123.0" fill="currentColor" stroke="none" font-size="8" text-anchor="start">y_sc=∞</text>
>     <path d="M 186.0 164.8 A 58.9 58.9 0 0 1 167.6 180.0" stroke-width="1.1"/>
>     <text x="182.0" y="186.0" fill="currentColor" stroke="none" font-size="8" text-anchor="start">l_B=0.033λ</text>
>     <text x="140.0" y="22.0" fill="currentColor" stroke="none" font-size="9" text-anchor="middle">Ví dụ 11.7: Phối hợp stub (y-chart)</text>
>   </g>
> </svg>

> **Question #2: Tính hai nghiệm $(\ell_A, d_A)$, $(\ell_B, d_B)$, $Y_s$ và $s$ từng đoạn**
>
> Quay WTG từ $y_L$ tới $A, B$ để tìm $\ell_A, \ell_B$, và từ $y_{sc} = \infty$ ($0^\circ$) tới $\mp j1.06$ để tìm $d_A, d_B$.

> **Answer #2: Tính hai nghiệm $(\ell_A, d_A)$, $(\ell_B, d_B)$, $Y_s$ và $s$ từng đoạn**
>
> - **Nghiệm A** ($y_A = 1 + j1.06$):
>   - Khoảng cách đặt stub: quay WTG $321.34^\circ \to 62.06^\circ$ ($\Delta\theta = 259.28^\circ$) $\Rightarrow \ell_A = \dfrac{259.28}{720}\lambda = 0.360\lambda$.
>   - Cần stub $y_{sA} = -j1.06$ ($Y_{sA} = -j10.6$ mS); quay WTG từ $y_{sc}=\infty$ ($0^\circ$) tới $-j1.06$ ($-86.6^\circ$) $\Rightarrow d_A = \dfrac{86.6}{720}\lambda = 0.120\lambda$.
> - **Nghiệm B** ($y_B = 1 - j1.06$):
>   - Khoảng cách đặt stub: quay WTG $321.34^\circ \to 297.94^\circ$ ($\Delta\theta = 23.40^\circ$) $\Rightarrow \ell_B = \dfrac{23.40}{720}\lambda = 0.0325\lambda$.
>   - Cần stub $y_{sB} = +j1.06$ ($Y_{sB} = +j10.6$ mS); chiều dài $d_B = 0.5\lambda - d_A = 0.380\lambda$.
>
> (Đồ thị Smith sách đọc: $\ell_A = 0.36\lambda, \ell_B = 0.032\lambda, d_A = 0.1222\lambda, d_B = 0.3778\lambda, Y_s = \mp j10.4$ mS.)
>
> **SWR trên các đoạn**: đoạn nguồn–stub $s = 1$; đoạn tải–stub $s = 2.76$; trong stub ngắn mạch $s = \infty$.


### Bài 11.14: Phối hợp stub đơn cho tải $100 - j80\ \Omega$ (Bài tập 11.7)

#### Đề bài

Thiết kế bộ phối hợp trở kháng bằng stub ngắn mạch đơn mắc song song để phối hợp tải $Z_L = 100 - j80\ \Omega$ với đường dây không tổn hao $Z_0 = 75\ \Omega$. Tìm hai nghiệm $(\ell_A, d_A)$, $(\ell_B, d_B)$ và dẫn nạp vào của stub. (Bài tập 11.7, trang 512)

> **Question #1: Xác định $y_L$, hai giao điểm $A, B$, các độ dài $\ell, d$ và $Y_s$**
>
> Áp dụng quy trình giống Ví dụ 11.7 trên đồ thị dẫn nạp Smith.

> **Answer #1: Xác định $y_L$, hai giao điểm $A, B$, các độ dài $\ell, d$ và $Y_s$**
>
> $$z_L = \frac{100 - j80}{75} = 1.333 - j1.067 \implies y_L = \frac{1}{z_L} = 0.457 + j0.366$$
>
> Trên đồ thị dẫn nạp: $|\Gamma| = 0.4356$, $\theta_{yL} = 131.92^\circ$, $s = 2.544$. Hai giao điểm với vòng tròn $g = 1$:
>
> - $A$: $y_A = 1 + j0.967$ (góc $64.18^\circ$).
> - $B$: $y_B = 1 - j0.967$ (góc $295.82^\circ$).
>
> Kết quả hai nghiệm:
>
> - **Nghiệm A**: $\ell_A = \dfrac{131.92 - 64.18}{720}\lambda = 0.094\lambda$, $y_{sA} = -j0.967$ ($Y_{sA} = -j12.90$ mS), $d_A = 0.128\lambda$.
> - **Nghiệm B**: $\ell_B = \dfrac{131.92 + 64.18}{720}\lambda = 0.272\lambda$, $y_{sB} = +j0.967$ ($Y_{sB} = +j12.90$ mS), $d_B = 0.372\lambda$.
>
> (Đồ thị Smith sách đọc: $\ell_A = 0.093\lambda, \ell_B = 0.272\lambda, d_A = 0.126\lambda, d_B = 0.374\lambda, Y_s = \pm j12.67$ mS.)
>
> > <svg xmlns="http://www.w3.org/2000/svg" viewBox="-16 0 342 260" width="342" height="260" role="img" aria-label="Smith chart Bài tập 11.7">
>   <g stroke="currentColor" fill="none" font-family="sans-serif" font-size="10">
>     <circle cx="140" cy="128" r="100" stroke-width="1.5"/>
>     <line x1="40" y1="128" x2="240" y2="128" stroke-width="0.8" stroke-opacity="0.6"/>
>     <line x1="140" y1="28" x2="140" y2="228" stroke-width="0.6" stroke-opacity="0.25" stroke-dasharray="3 3"/>
>     <circle cx="190.0" cy="128" r="50.0" stroke-width="1.3" stroke-opacity="0.9"/>
>     <text x="143.0" y="140.0" fill="currentColor" stroke="none" font-size="9" text-anchor="start">g=1</text>
>     <circle cx="140" cy="128" r="43.6" stroke-width="1.3" stroke-dasharray="5 3"/>
>     <text x="186.6" y="123.0" fill="currentColor" stroke="none" font-size="9" text-anchor="start">s=2.54</text>
>     <line x1="140" y1="128" x2="110.9" y2="95.6" stroke-width="0.9" stroke-opacity="0.75" stroke-dasharray="3 2"/>
>     <line x1="140" y1="128" x2="159.0" y2="88.8" stroke-width="0.9" stroke-opacity="0.75" stroke-dasharray="3 2"/>
>     <line x1="140" y1="128" x2="159.0" y2="167.2" stroke-width="0.9" stroke-opacity="0.75" stroke-dasharray="3 2"/>
>     <circle cx="110.9" cy="95.6" r="3" fill="currentColor" stroke="none"/>
>     <text x="105.9" y="90.6" fill="currentColor" stroke="none" font-size="8" text-anchor="end">y_L (132°)</text>
>     <circle cx="159.0" cy="88.8" r="3" fill="currentColor" stroke="none"/>
>     <text x="163.0" y="82.8" fill="currentColor" stroke="none" font-size="8" text-anchor="start">A (1+j0.97)</text>
>     <circle cx="159.0" cy="167.2" r="3" fill="currentColor" stroke="none"/>
>     <text x="163.0" y="179.2" fill="currentColor" stroke="none" font-size="8" text-anchor="start">B (1-j0.97)</text>
>     <circle cx="240.0" cy="128.0" r="3" fill="none" stroke-width="1.4"/>
>     <text x="243.0" y="123.0" fill="currentColor" stroke="none" font-size="8" text-anchor="start">y_sc=∞</text>
>     <path d="M 102.9 86.7 A 55.6 55.6 0 0 1 164.2 78.0" stroke-width="1.1"/>
>     <text x="142.0" y="64.0" fill="currentColor" stroke="none" font-size="8" text-anchor="middle">l_A=0.094λ</text>
>     <text x="140.0" y="22.0" fill="currentColor" stroke="none" font-size="9" text-anchor="middle">Bài tập 11.7: Phối hợp stub (y-chart)</text>
>   </g>
> </svg>


### Bài 11.15: Quá độ với xung bậc thang (Ví dụ 11.8)

#### Đề bài

Một đường dây dài $\ell = 100$ m có $Z_0 = 50\ \Omega$, $u = 10^8$ m/s, tải $Z_L = 200\ \Omega$, nối nguồn DC bậc thang $V_g = 12$ V có nội trở $Z_g = 100\ \Omega$ (đóng khóa lúc $t = 0$). Hãy tính điện áp và dòng điện tại hai đầu nguồn ($z = 0$) và tải ($z = \ell$) trong khoảng $0 < t < 6\ \mu$s. (Ví dụ 11.8, trang 514)

> **Question #1: Tính $\Gamma_G, \Gamma_L, t_1, V_0, I_0$ và giá trị xác lập**
>
> Xác định các tham số nền tảng để lập sơ đồ phản xạ cho cả điện áp và dòng điện.

> **Answer #1: Tính $\Gamma_G, \Gamma_L, t_1, V_0, I_0$ và giá trị xác lập**
>
> $$\Gamma_G = \frac{100 - 50}{100 + 50} = \frac{1}{3}, \qquad \Gamma_L = \frac{200 - 50}{200 + 50} = \frac{3}{5}, \qquad t_1 = \frac{\ell}{u} = \frac{100}{10^8} = 1\ \mu\text{s}$$
>
> $$V_0 = \frac{Z_0}{Z_g + Z_0}V_g = \frac{50}{150}(12) = 4\ \text{V}, \qquad I_0 = \frac{V_0}{Z_0} = 80\ \text{mA}$$
>
> Giá trị xác lập ($t \to \infty$):
>
> $$V_\infty = \frac{200}{300}(12) = 8\ \text{V}, \qquad I_\infty = \frac{12}{300} = 40\ \text{mA}$$

> **Question #2: Lập bảng giá trị $V(0,t), V(\ell,t), I(0,t), I(\ell,t)$ từ $0$ đến $6\ \mu$s**
>
> Dùng sơ đồ phản xạ điện áp ($\Gamma_G = 1/3, \Gamma_L = 3/5$) và dòng điện ($-\Gamma_G = -1/3, -\Gamma_L = -3/5$).

> **Answer #2: Lập bảng giá trị $V(0,t), V(\ell,t), I(0,t), I(\ell,t)$ từ $0$ đến $6\ \mu$s**
>
> Các tia sóng điện áp liên tiếp: $4, \; 2.4, \; 0.8, \; 0.48, \; 0.16, \; 0.096, \; 0.032$ V.
> Các tia sóng dòng điện liên tiếp: $80, \; -48, \; 16, \; -9.6, \; 3.2, \; -1.92, \; 0.64$ mA.
>
> | Khoảng $t$ ($\mu$s) | $V(0,t)$ (V) | $I(0,t)$ (mA) | Khoảng $t$ ($\mu$s) | $V(\ell,t)$ (V) | $I(\ell,t)$ (mA) |
> |---|---|---|---|---|---|
> | $0 < t < 2$ | $4.000$ | $80.00$ | $0 < t < 1$ | $0$ | $0$ |
> | $2 < t < 4$ | $7.200$ | $48.00$ | $1 < t < 3$ | $6.400$ | $32.00$ |
> | $4 < t < 6$ | $7.840$ | $41.60$ | $3 < t < 5$ | $7.680$ | $38.40$ |
> | $6 < t < 8$ | $7.968$ | $40.32$ | $5 < t < 7$ | $7.936$ | $39.68$ |
>
> Khi $t \to \infty$, $V \to 8$ V và $I \to 40$ mA. Kiểm tra tại tải: $I(\ell, t) = V(\ell, t)/200\ \Omega$ khớp từng bậc.


### Bài 11.16: Quá độ khi tải ngắn mạch và hở mạch (Bài tập 11.8)

#### Đề bài

Lặp lại Ví dụ 11.8 ($V_g = 12$ V, $Z_g = 100\ \Omega$, $Z_0 = 50\ \Omega$, $t_1 = 1\ \mu$s, $\Gamma_G = 1/3$, $V_0 = 4$ V, $I_0 = 80$ mA) khi đường dây (a) bị ngắn mạch ($Z_L = 0$) và (b) bị hở mạch ($Z_L = \infty$). (Bài tập 11.8, trang 518)

> **Question #1: Điện áp và dòng điện trong trường hợp ngắn mạch ($Z_L = 0$)**
>
> Với $\Gamma_L = -1$ ($-\Gamma_L = +1$), tính các bậc giá trị của $V(0,t), V(\ell,t), I(0,t), I(\ell,t)$ và giới hạn $t \to \infty$.

> **Answer #1: Điện áp và dòng điện trong trường hợp ngắn mạch ($Z_L = 0$)**
>
> Tia điện áp: $4, \; -4, \; -4/3, \; 4/3, \; 4/9, \dots$ V. Tia dòng điện: $80, \; 80, \; -80/3, \; -80/3, \; 80/9, \dots$ mA.
>
> - $V(\ell, t) = 0$ mọi lúc.
> - $V(0, t)$: $4$ V ($0$–$2\ \mu$s), $-4/3$ V ($2$–$4\ \mu$s), $+4/9$ V ($4$–$6\ \mu$s) $\to V_\infty = 0$.
> - $I(0, t)$: $80$ mA ($0$–$2$), $133.33$ mA ($2$–$4$), $115.56$ mA ($4$–$6$) $\to I_\infty = 12/100 = 120$ mA.
> - $I(\ell, t)$: $0$ ($0$–$1$), $160$ mA ($1$–$3$), $106.67$ mA ($3$–$5$), $124.44$ mA ($5$–$7$) $\to I_\infty = 120$ mA.
>
> Khớp Hình 11.33 trang 519.

> **Question #2: Điện áp và dòng điện trong trường hợp hở mạch ($Z_L = \infty$)**
>
> Với $\Gamma_L = +1$ ($-\Gamma_L = -1$), tính các bậc giá trị tương ứng.

> **Answer #2: Điện áp và dòng điện trong trường hợp hở mạch ($Z_L = \infty$)**
>
> - $I(\ell, t) = 0$ mọi lúc.
> - $V(0, t)$: $4$ V ($0$–$2\ \mu$s), $9.333$ V ($2$–$4$), $11.11$ V ($4$–$6$) $\to V_\infty = 12$ V.
> - $V(\ell, t)$: $0$ ($0$–$1$), $8$ V ($1$–$3$), $10.67$ V ($3$–$5$), $11.56$ V ($5$–$7$) $\to V_\infty = 12$ V.
> - $I(0, t)$: $80$ mA ($0$–$2$), $26.67$ mA ($2$–$4$), $8.89$ mA ($4$–$6$) $\to I_\infty = 0$.
>
> Khớp Hình 11.34 trang 520.


### Bài 11.17: Quá độ với xung chữ nhật hữu hạn (Ví dụ 11.9)

#### Đề bài

Một đường dây $Z_0 = 75\ \Omega$, dài $\ell = 60$ m, $u = 0.1c$, nối tải $Z_L = 100\ \Omega$ và nguồn nội trở $Z_g = 25\ \Omega$. Nguồn phát một xung chữ nhật biên độ $4$ V, độ rộng $5\ \mu$s. Hãy xác định $I(0, t)$ và $I(\ell, t)$ trong khoảng $0 < t < 15\ \mu$s. (Ví dụ 11.9, trang 521)

> **Question #1: Tính $\Gamma_G, \Gamma_L, t_1, V_0, I_0$ và các xung chồng lấn**
>
> Lưu ý thời gian khứ hồi $2t_1 = 4\ \mu$s nhỏ hơn độ rộng xung $5\ \mu$s nên các xung tới và phản xạ bị chồng lấn.

> **Answer #1: Tính $\Gamma_G, \Gamma_L, t_1, V_0, I_0$ và các xung chồng lấn**
>
> $$\Gamma_G = \frac{25 - 75}{25 + 75} = -\frac{1}{2}, \qquad \Gamma_L = \frac{100 - 75}{100 + 75} = \frac{1}{7}, \qquad t_1 = \frac{60}{3\times 10^7} = 2\ \mu\text{s}$$
>
> $$V_0 = \frac{75}{100}(4) = 3\ \text{V}, \qquad I_0 = \frac{4}{100} = 40\ \text{mA}$$
>
> Hệ số phản xạ dòng điện: $-\Gamma_L = -1/7$, $-\Gamma_G = +1/2$.
>
> - Tại đầu nguồn ($z = 0$): các xung rộng $5\ \mu$s xuất hiện tại $0, 4, 8, 12\ \mu$s có biên độ tổng (tới + phản xạ): $+40$, $-8.571$, $+0.6122$, $-0.0437$ mA.
> - Tại đầu tải ($z = \ell$): các xung rộng $5\ \mu$s xuất hiện tại $2, 6, 10\ \mu$s có biên độ điện áp tổng $+3.429$, $-0.2449$, $+0.0175$ V (chia $100\ \Omega$ ra dòng điện).

> **Question #2: Bảng giá trị từng đoạn của $I(0,t)$ và $I(\ell,t)$ ($0 < t < 15\ \mu$s)**
>
> Cộng chồng các xung theo từng khoảng thời gian rời rạc.

> **Answer #2: Bảng giá trị từng đoạn của $I(0,t)$ và $I(\ell,t)$ ($0 < t < 15\ \mu$s)**
>
> | Khoảng $t$ ($\mu$s) | $I(0,t)$ (mA) | Khoảng $t$ ($\mu$s) | $V(\ell,t)$ (V) | $I(\ell,t)$ (mA) |
> |---|---|---|---|---|
> | $[0, 4)$ | $40.00$ | $[0, 2)$ | $0$ | $0$ |
> | $[4, 5)$ | $31.43$ | $[2, 6)$ | $3.429$ | $34.29$ |
> | $[5, 8)$ | $-8.571$ | $[6, 7)$ | $3.184$ | $31.84$ |
> | $[8, 9)$ | $-7.959$ | $[7, 10)$ | $-0.245$ | $-2.45$ |
> | $[9, 12)$ | $0.612$ | $[10, 11)$ | $-0.227$ | $-2.27$ |
> | $[12, 13)$ | $0.569$ | $[11, 14)$ | $0.017$ | $0.17$ |
> | $[13, 15)$ | $-0.044$ | $[14, 15)$ | $0.016$ | $0.16$ |


### Bài 11.18: Quá độ với xung tam giác (Bài tập 11.9)

#### Đề bài

Lặp lại Ví dụ 11.9 ($Z_0 = 75\ \Omega$, $Z_L = 100\ \Omega$, $Z_g = 25\ \Omega$, $t_1 = 2\ \mu$s, $\Gamma_G = -1/2$, $\Gamma_L = 1/7$) nếu xung chữ nhật được thay bằng xung tam giác tăng tuyến tính từ $0$ đến $10$ V trong khoảng $0 \le t \le 2\ \mu$s (và bằng $0$ ngoài khoảng đó). (Bài tập 11.9, trang 523)

> **Question #1: Xác định biên độ đỉnh các xung tam giác tại $z = 0$ và $z = \ell$**
>
> Vì độ rộng xung $2\ \mu$s nhỏ hơn thời gian khứ hồi $2t_1 = 4\ \mu$s, các xung tam giác **không** chồng lấn nhau.

> **Answer #1: Xác định biên độ đỉnh các xung tam giác tại $z = 0$ và $z = \ell$**
>
> Dòng ban đầu cực đại: $(I_0)_{\max} = \dfrac{10}{25 + 75} = 100$ mA. Các xung tam giác rộng $2\ \mu$s tách rời nhau hoàn toàn:
>
> - **Tại đầu nguồn $I(0,t)$** (mỗi xung nhân thêm $(-\Gamma_L)(-\Gamma_G) = -1/14$):
>   - $0 \le t \le 2\ \mu$s: đỉnh $+100$ mA.
>   - $4 \le t \le 6\ \mu$s: đỉnh $100\left(-\frac{1}{7}\right)\left(1 + \frac{1}{2}\right) = -21.43$ mA.
>   - $8 \le t \le 10\ \mu$s: đỉnh $-21.43\left(-\frac{1}{14}\right) = +1.531$ mA (sách in $1.521$ mA do làm tròn).
> - **Tại đầu tải $I(\ell,t)$**:
>   - $2 \le t \le 4\ \mu$s: đỉnh $100\left(1 - \frac{1}{7}\right) = +85.71$ mA.
>   - $6 \le t \le 8\ \mu$s: đỉnh $85.71\left(-\frac{1}{14}\right) = -6.122$ mA.
>   - $10 \le t \le 12\ \mu$s: đỉnh $-6.122\left(-\frac{1}{14}\right) = +0.4373$ mA.


### Bài 11.19: Thông số đường dây vi dải (Ví dụ 11.10 & Bài tập 11.10)

#### Đề bài

Một đường dây vi dải có đế thạch anh nung chảy ($\varepsilon_r = 3.8$). Hãy tính (a) $\varepsilon_{\text{eff}}$, (b) $Z_0$, (c) bước sóng $\lambda$ ở $10$ GHz cho hai trường hợp: $w/h = 4.5$ (Ví dụ 11.10, trang 527) và $w/h = 0.8$ (Bài tập 11.10, trang 527).

> **Question #1: Trường hợp dải rộng $w/h = 4.5$ (Ví dụ 11.10)**
>
> Áp dụng công thức $\varepsilon_{\text{eff}}$, nhánh $w/h \ge 1$ của $Z_0$, và $\lambda = c/(f\sqrt{\varepsilon_{\text{eff}}})$.

> **Answer #1: Trường hợp dải rộng $w/h = 4.5$ (Ví dụ 11.10)**
>
> - (a) $\varepsilon_{\text{eff}} = \dfrac{3.8 + 1}{2} + \dfrac{3.8 - 1}{2\sqrt{1 + 12/4.5}} = 2.4 + 0.7311 = 3.131$.
> - (b) Với $w/h = 4.5 \ge 1$:
>
> $$Z_0 = \frac{120\pi}{\sqrt{3.131}\left[4.5 + 1.393 + 0.667\ln(4.5 + 1.444)\right]} = \frac{376.99}{1.7695 \times 7.082} = 30.08\ \Omega$$
>
> *Lưu ý*: Sách in nhầm đáp số $Z_0 = 9.576\ \Omega$; thay đúng số vào công thức (11.71b) cho $30.08\ \Omega$.
>
> - (c) $\lambda = \dfrac{c}{f\sqrt{\varepsilon_{\text{eff}}}} = \dfrac{3\times 10^8}{10^{10}\sqrt{3.131}} = 16.95\ \text{mm}$ (sách: $16.9$ mm).

> **Question #2: Trường hợp dải hẹp $w/h = 0.8$ (Bài tập 11.10)**
>
> Áp dụng nhánh $w/h \le 1$ của $Z_0 = \dfrac{60}{\sqrt{\varepsilon_{\text{eff}}}}\ln\left(\dfrac{8h}{w} + \dfrac{w}{4h}\right)$.

> **Answer #2: Trường hợp dải hẹp $w/h = 0.8$ (Bài tập 11.10)**
>
> - (a) $\varepsilon_{\text{eff}} = 2.4 + \dfrac{1.4}{\sqrt{1 + 12/0.8}} = 2.4 + \dfrac{1.4}{4} = 2.750$.
> - (b) $Z_0 = \dfrac{60}{\sqrt{2.75}}\ln\left(\dfrac{8}{0.8} + \dfrac{0.8}{4}\right) = 36.18 \times \ln(10.2) = 84.03\ \Omega$.
> - (c) $\lambda = \dfrac{3\times 10^8}{10^{10}\sqrt{2.75}} = 18.09\ \text{mm}$.
>
> Khớp tuyệt đối đáp số sách ($2.75$, $84.03\ \Omega$, $18.09$ mm), đồng thời khẳng định số hạng đúng trong $\ln$ là $w/(4h)$.


### Bài 11.20: Suy hao đường dây vi dải (Ví dụ 11.11 & Bài tập 11.11)

#### Đề bài

(1) Tại $10$ GHz, một vi dải có $h = 1$ mm, $w = 0.8$ mm, $\varepsilon_r = 6.6$, $\tan\theta = 10^{-4}$, $\sigma_c = 5.8\times 10^7$ S/m. Hãy tính $\alpha_c$ và $\alpha_d$. (Ví dụ 11.11, trang 527)
(2) Tính suy hao dẫn $\alpha_c$ ở $20$ GHz của vi dải đồng ($w = 2.5$ mm, $Z_0 = 50\ \Omega$). (Bài tập 11.11, trang 528)

> **Question #1: Tính $\alpha_c$ và $\alpha_d$ ở $10$ GHz (Ví dụ 11.11)**
>
> Tính $\varepsilon_{\text{eff}}, Z_0, R_s, \lambda$ rồi áp dụng công thức $\alpha_c$ và $\alpha_d$ (đơn vị dB/m).

> **Answer #1: Tính $\alpha_c$ và $\alpha_d$ ở $10$ GHz (Ví dụ 11.11)**
>
> Với $w/h = 0.8$ và $\varepsilon_r = 6.6$:
>
> $$\varepsilon_{\text{eff}} = \frac{6.6 + 1}{2} + \frac{6.6 - 1}{2\sqrt{1 + 12/0.8}} = 3.8 + \frac{2.8}{4} = 4.50$$
>
> $$Z_0 = \frac{60}{\sqrt{4.5}}\ln\left(\frac{8}{0.8} + \frac{0.8}{4}\right) = 65.69\ \Omega$$
>
> Điện trở mặt: $R_s = \sqrt{\dfrac{\pi(10^{10})(4\pi\times 10^{-7})}{5.8\times 10^7}} = 2.609\times 10^{-2}\ \Omega$.
>
> $$\alpha_c = 8.686\,\frac{2.609\times 10^{-2}}{(0.8\times 10^{-3})(65.69)} = 4.312\ \text{dB/m}$$
>
> Bước sóng $\lambda = \dfrac{3\times 10^8}{10^{10}\sqrt{4.5}} = 14.14\ \text{mm}$, nên:
>
> $$\alpha_d = 27.3\,\frac{(4.5 - 1)(6.6)}{(6.6 - 1)(4.5)}\,\frac{10^{-4}}{14.14\times 10^{-3}} = 0.1770\ \text{dB/m}$$
>
> *Lưu ý*: Sách in nhầm $(7.2/2) + (5.6/2)/4 = 4.3$ thay vì $(7.6/2) + (5.6/2)/4 = 4.5$ nên thu được $Z_0 = 67.17\ \Omega$, $\alpha_c = 4.217$ dB/m, $\alpha_d = 0.1706$ dB/m.

> **Question #2: Tính suy hao dẫn $\alpha_c$ ở $20$ GHz (Bài tập 11.11)**
>
> Dùng trực tiếp $R_s = \sqrt{\pi f\mu_0/\sigma_c}$ và $\alpha_c = 8.686\,R_s/(w Z_0)$.

> **Answer #2: Tính suy hao dẫn $\alpha_c$ ở $20$ GHz (Bài tập 11.11)**
>
> $$R_s = \sqrt{\frac{\pi(2\times 10^{10})(4\pi\times 10^{-7})}{5.8\times 10^7}} = 3.690\times 10^{-2}\ \Omega$$
>
> $$\alpha_c = 8.686\,\frac{3.690\times 10^{-2}}{(2.5\times 10^{-3})(50)} = 2.564\ \text{dB/m}$$
>
> Khớp đáp số sách $2.564$ dB/m.
