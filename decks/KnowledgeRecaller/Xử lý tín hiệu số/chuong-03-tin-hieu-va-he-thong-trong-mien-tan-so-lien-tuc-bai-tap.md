# Xử lý tín hiệu số

## Chương 3: Biểu diễn hệ thống và tín hiệu rời rạc trong miền tần số liên tục

### Dạng 1: Định nghĩa, tính đối xứng, biến đổi Fourier thuận và quan hệ với biến đổi Z

#### Đề bài

**Bài tập 3.1.** Chứng minh tính trực giao sau (với $l, n \in \mathbb{Z}$):

$$\int_{-\pi}^{\pi} e^{j\omega(l - n)}\,d\omega = \begin{cases} 2\pi & \text{nếu } l = n \\ 0 & \text{nếu } l \ne n \end{cases}$$

> **Question #1: Chứng minh tính trực giao của họ hàm $e^{j\omega n}$ trên $[-\pi, \pi]$**
>
> Trình bày chứng minh công thức $\int_{-\pi}^{\pi} e^{j\omega(l - n)}\,d\omega = 2\pi\delta(l - n)$ với $l, n$ nguyên.

> **Answer #1: Chứng minh tính trực giao của họ hàm $e^{j\omega n}$ trên $[-\pi, \pi]$**
>
> Xét hai trường hợp của hiệu nguyên $k = l - n$:
>
> - **Khi $l = n$ ($k = 0$):** $e^{j\omega \cdot 0} = 1$, do đó:
>
> $$\int_{-\pi}^{\pi} 1\,d\omega = \left.\omega\right|_{-\pi}^{\pi} = \pi - (-\pi) = 2\pi$$
>
> - **Khi $l \ne n$ ($k \in \mathbb{Z} \setminus \{0\}$):**
>
> $$\int_{-\pi}^{\pi} e^{j\omega k}\,d\omega = \left.\frac{e^{j\omega k}}{jk}\right|_{-\pi}^{\pi} = \frac{e^{j\pi k} - e^{-j\pi k}}{jk} = \frac{2j\sin(\pi k)}{jk} = \frac{2\sin(\pi k)}{k} = 0$$
>
> Vì $k$ là số nguyên khác $0$ nên $\sin(\pi k) = 0$. Đẳng thức đã được chứng minh.

#### Đề bài

**Bài tập 3.2.** Giả sử tín hiệu rời rạc $x(n)$ là phức: $x(n) = x_R(n) + j\,x_I(n)$. Hãy tìm quan hệ giữa $\text{Re}[X(e^{j\omega})]$, $\text{Im}[X(e^{j\omega})]$ với $x_R(n) = \text{Re}[x(n)]$ và $x_I(n) = \text{Im}[x(n)]$.

> **Question #1: Phần thực và phần ảo của $X(e^{j\omega})$ khi $x(n)$ phức**
>
> Viết biểu thức $\text{Re}[X(e^{j\omega})]$ và $\text{Im}[X(e^{j\omega})]$ theo $x_R(n) = \text{Re}[x(n)]$ và $x_I(n) = \text{Im}[x(n)]$.

> **Answer #1: Phần thực và phần ảo của $X(e^{j\omega})$ khi $x(n)$ phức**
>
> Áp dụng công thức Euler $e^{-j\omega n} = \cos(\omega n) - j\sin(\omega n)$ vào định nghĩa biến đổi Fourier:
>
> $$\begin{aligned} X(e^{j\omega}) &= \sum_{n=-\infty}^{\infty} [x_R(n) + j\,x_I(n)]\,[\cos(\omega n) - j\sin(\omega n)] \\ &= \sum_{n=-\infty}^{\infty} [x_R(n)\cos(\omega n) + x_I(n)\sin(\omega n)] + j\sum_{n=-\infty}^{\infty} [x_I(n)\cos(\omega n) - x_R(n)\sin(\omega n)] \end{aligned}$$
>
> Đồng nhất phần thực và phần ảo:
>
> $$\text{Re}[X(e^{j\omega})] = \sum_{n=-\infty}^{\infty} \left[x_R(n)\cos(\omega n) + x_I(n)\sin(\omega n)\right]$$
>
> $$\text{Im}[X(e^{j\omega})] = \sum_{n=-\infty}^{\infty} \left[x_I(n)\cos(\omega n) - x_R(n)\sin(\omega n)\right]$$

#### Đề bài

**Bài tập 3.3.** Hãy tìm quan hệ giữa $\text{Re}[X(e^{j\omega})]$ và $\text{Im}[X(e^{j\omega})]$ với $x(n)$ nếu:

- a) $x(n)$ thực
- b) $x(n)$ thực và chẵn
- c) $x(n)$ thực và lẻ

> **Question #1: Câu a ($x(n)$ thực)**
>
> Khi $x(n)$ thực, viết $\text{Re}[X(e^{j\omega})]$, $\text{Im}[X(e^{j\omega})]$ và nêu tính chất đối xứng liên hợp của $X(e^{j\omega})$.

> **Answer #1: Câu a ($x(n)$ thực)**
>
> Thay $x_I(n) = 0$ và $x_R(n) = x(n)$ vào kết quả BT 3.2:
>
> $$\text{Re}[X(e^{j\omega})] = \sum_{n=-\infty}^{\infty} x(n)\cos(\omega n) \qquad (\text{hàm chẵn theo } \omega)$$
>
> $$\text{Im}[X(e^{j\omega})] = -\sum_{n=-\infty}^{\infty} x(n)\sin(\omega n) \qquad (\text{hàm lẻ theo } \omega)$$
>
> Do đó $X(e^{j\omega})$ đối xứng liên hợp: $X(e^{-j\omega}) = X^*(e^{j\omega})$, kéo theo $|X(e^{-j\omega})| = |X(e^{j\omega})|$ (chẵn) và $\arg[X(e^{-j\omega})] = -\arg[X(e^{j\omega})]$ (lẻ).

> **Question #2: Câu b ($x(n)$ thực và chẵn)**
>
> Khi $x(n)$ thực và chẵn ($x(-n) = x(n)$), tìm $\text{Re}[X(e^{j\omega})]$ và $\text{Im}[X(e^{j\omega})]$.

> **Answer #2: Câu b ($x(n)$ thực và chẵn)**
>
> Do $x(n)$ chẵn và $\sin(\omega n)$ lẻ nên tích $x(n)\sin(\omega n)$ lẻ, tổng trên $(-\infty, \infty)$ triệt tiêu; còn $x(n)\cos(\omega n)$ chẵn:
>
> $$\text{Im}[X(e^{j\omega})] = 0$$
>
> $$X(e^{j\omega}) = \text{Re}[X(e^{j\omega})] = x(0) + 2\sum_{n=1}^{\infty} x(n)\cos(\omega n)$$
>
> Phổ $X(e^{j\omega})$ là hàm **thực và chẵn** theo $\omega$.

> **Question #3: Câu c ($x(n)$ thực và lẻ)**
>
> Khi $x(n)$ thực và lẻ ($x(-n) = -x(n)$, $x(0) = 0$), tìm $\text{Re}[X(e^{j\omega})]$ và $\text{Im}[X(e^{j\omega})]$.

> **Answer #3: Câu c ($x(n)$ thực và lẻ)**
>
> Do $x(n)$ lẻ và $\cos(\omega n)$ chẵn nên tổng $\text{Re}[X(e^{j\omega})]$ triệt tiêu; còn $x(n)\sin(\omega n)$ chẵn:
>
> $$\text{Re}[X(e^{j\omega})] = 0$$
>
> $$\text{Im}[X(e^{j\omega})] = -2\sum_{n=1}^{\infty} x(n)\sin(\omega n), \qquad X(e^{j\omega}) = -2j\sum_{n=1}^{\infty} x(n)\sin(\omega n)$$
>
> Phổ $X(e^{j\omega})$ là hàm **thuần ảo và lẻ** theo $\omega$.

#### Đề bài

**Bài tập 3.4.** Hãy tìm quan hệ giữa $\text{Re}[X(e^{j\omega})]$ và $\text{Im}[X(e^{j\omega})]$ với $x(n) = j\,x_I(n)$ nếu:

- a) $x(n)$ thuần ảo
- b) $x(n)$ thuần ảo và chẵn
- c) $x(n)$ thuần ảo và lẻ

> **Question #1: Câu a ($x(n)$ thuần ảo)**
>
> Khi $x(n) = j\,x_I(n)$ thuần ảo, viết $\text{Re}[X(e^{j\omega})]$, $\text{Im}[X(e^{j\omega})]$ và tính chất đối xứng của $X(e^{j\omega})$.

> **Answer #1: Câu a ($x(n)$ thuần ảo)**
>
> Thay $x_R(n) = 0$ vào kết quả BT 3.2:
>
> $$\text{Re}[X(e^{j\omega})] = \sum_{n=-\infty}^{\infty} x_I(n)\sin(\omega n) \qquad (\text{hàm lẻ theo } \omega)$$
>
> $$\text{Im}[X(e^{j\omega})] = \sum_{n=-\infty}^{\infty} x_I(n)\cos(\omega n) \qquad (\text{hàm chẵn theo } \omega)$$
>
> Do đó $X(e^{-j\omega}) = -X^*(e^{j\omega})$ (đối xứng phản liên hợp).

> **Question #2: Câu b ($x(n)$ thuần ảo và chẵn)**
>
> Khi $x(n) = j\,x_I(n)$ thuần ảo và chẵn ($x_I(-n) = x_I(n)$), tìm $\text{Re}[X(e^{j\omega})]$ và $\text{Im}[X(e^{j\omega})]$.

> **Answer #2: Câu b ($x(n)$ thuần ảo và chẵn)**
>
> Vì $x_I(n)\sin(\omega n)$ là hàm lẻ nên tổng $\text{Re}[X(e^{j\omega})] = 0$:
>
> $$\text{Re}[X(e^{j\omega})] = 0$$
>
> $$X(e^{j\omega}) = j\,\text{Im}[X(e^{j\omega})] = j\left[x_I(0) + 2\sum_{n=1}^{\infty} x_I(n)\cos(\omega n)\right]$$
>
> Phổ $X(e^{j\omega})$ là hàm **thuần ảo và chẵn** theo $\omega$.

> **Question #3: Câu c ($x(n)$ thuần ảo và lẻ)**
>
> Khi $x(n) = j\,x_I(n)$ thuần ảo và lẻ ($x_I(-n) = -x_I(n)$, $x_I(0) = 0$), tìm $\text{Re}[X(e^{j\omega})]$ và $\text{Im}[X(e^{j\omega})]$.

> **Answer #3: Câu c ($x(n)$ thuần ảo và lẻ)**
>
> Vì $x_I(n)\cos(\omega n)$ là hàm lẻ nên tổng $\text{Im}[X(e^{j\omega})] = 0$:
>
> $$\text{Im}[X(e^{j\omega})] = 0$$
>
> $$X(e^{j\omega}) = \text{Re}[X(e^{j\omega})] = 2\sum_{n=1}^{\infty} x_I(n)\sin(\omega n)$$
>
> Phổ $X(e^{j\omega})$ là hàm **thực và lẻ** theo $\omega$.

#### Đề bài

**Bài tập 3.5.** Cho tín hiệu đối xứng:

$$x(n) = \begin{cases} 1 & -3 \le n \le 3 \\ 0 & n \text{ còn lại} \end{cases}$$

Hãy tìm $X(e^{j\omega})$, $|X(e^{j\omega})|$, $\arg[X(e^{j\omega})]$, $A(e^{j\omega})$ và $\theta(\omega)$ (theo quy ước $X(e^{j\omega}) = A(e^{j\omega})e^{j\theta(\omega)} = |X(e^{j\omega})|e^{j\arg[X]}$).

> **Question #1: Biến đổi Fourier, phổ biên độ và phổ pha của dãy chữ nhật đối xứng**
>
> Tìm $X(e^{j\omega})$, $A(e^{j\omega})$, $\theta(\omega)$, $|X(e^{j\omega})|$ và $\arg[X(e^{j\omega})]$ trên $[-\pi, \pi]$.

> **Answer #1: Biến đổi Fourier, phổ biên độ và phổ pha của dãy chữ nhật đối xứng**
>
> Áp dụng định nghĩa biến đổi Fourier (tín hiệu thực và chẵn dài $7$ mẫu):
>
> $$X(e^{j\omega}) = \sum_{n=-3}^{3} e^{-j\omega n} = 1 + 2\cos\omega + 2\cos(2\omega) + 2\cos(3\omega)$$
>
> Thu gọn bằng tổng cấp số nhân $e^{j3\omega}\dfrac{1 - e^{-j7\omega}}{1 - e^{-j\omega}}$:
>
> $$X(e^{j\omega}) = \frac{\sin\left(\frac{7\omega}{2}\right)}{\sin\left(\frac{\omega}{2}\right)} \qquad \left(\text{tại } \omega = 0:\; X(e^{j0}) = 7\right)$$
>
> Theo quy ước giáo trình:
>
> - **Hàm biên độ thực:** $A(e^{j\omega}) = \dfrac{\sin(7\omega/2)}{\sin(\omega/2)}$ (nhận giá trị âm khi $\frac{2\pi}{7} < |\omega| < \frac{4\pi}{7}$ và $\frac{6\pi}{7} < |\omega| \le \pi$).
> - **Pha tuyến tính liên tục:** $\theta(\omega) = 0$.
> - **Phổ biên độ không âm:** $|X(e^{j\omega})| = \left|\dfrac{\sin(7\omega/2)}{\sin(\omega/2)}\right|$.
> - **Phổ pha:** $\arg[X(e^{j\omega})] = \arg[A(e^{j\omega})] = \begin{cases} 0 & A(e^{j\omega}) \ge 0 \\ \pm\pi & A(e^{j\omega}) < 0 \end{cases}$ (đổi dấu nhảy $\pi$ tại $\omega = \pm\frac{2\pi}{7}, \pm\frac{4\pi}{7}, \pm\frac{6\pi}{7}$ trên $[-\pi, \pi]$).

#### Đề bài

**Bài tập 3.6.** Hãy tính biến đổi Fourier từ biến đổi $Z$ của các dãy sau đây:

- a) $x_1(n) = 3^n\,u(n)$
- b) $x_2(n) = (-1)^n\,u(n)$

> **Question #1: Câu a ($x_1(n) = 3^n u(n)$)**
>
> Tìm biến đổi $Z$ của $x_1(n) = 3^n u(n)$ và cho biết biến đổi Fourier $X_1(e^{j\omega})$ có tồn tại không.

> **Answer #1: Câu a ($x_1(n) = 3^n u(n)$)**
>
> Biến đổi $Z$ của $x_1(n)$ là:
>
> $$X_1(Z) = \frac{1}{1 - 3Z^{-1}}, \qquad RC[X_1(Z)]: |Z| > 3$$
>
> Để suy ra biến đổi Fourier bằng phép thế $Z = e^{j\omega}$, miền hội tụ phải chứa vòng tròn đơn vị $|Z| = 1$. Vì $|Z| > 3$ **không chứa** $|Z| = 1$ (tổng $\sum_{n=0}^{\infty}|3^n| = \infty$), nên **biến đổi Fourier của $x_1(n)$ không tồn tại**.

> **Question #2: Câu b ($x_2(n) = (-1)^n u(n)$)**
>
> Tìm biến đổi $Z$ của $x_2(n) = (-1)^n u(n)$ và kết luận về biến đổi Fourier $X_2(e^{j\omega})$.

> **Answer #2: Câu b ($x_2(n) = (-1)^n u(n)$)**
>
> Biến đổi $Z$ của $x_2(n)$ là:
>
> $$X_2(Z) = \frac{1}{1 + Z^{-1}} = \frac{Z}{Z + 1}, \qquad RC[X_2(Z)]: |Z| > 1$$
>
> Điểm cực $Z_p = -1$ nằm **ngay trên** vòng tròn đơn vị $|Z| = 1$ (chuỗi $\sum_{n=0}^{\infty}|(-1)^n| = \infty$ không hội tụ tuyệt đối):
>
> - **Theo nghĩa hàm thông thường (quy ước giáo trình):** $RC$ không chứa vòng tròn đơn vị nên **biến đổi Fourier không tồn tại**.
> - **Mở rộng theo nghĩa phân bố (hàm xung Dirac):**
>
> $$X_2(e^{j\omega}) = \frac{1}{1 + e^{-j\omega}} + \pi\sum_{k=-\infty}^{\infty} \delta(\omega - \pi - 2k\pi)$$

#### Đề bài

**Bài tập 3.7.** Hãy đánh giá hình học $X(e^{j\frac{\pi}{4}})$ nếu biết biến đổi $Z$ như sau:

$$X(Z) = 5\,\frac{Z - 2e^{j\frac{\pi}{6}}}{\left(Z - \frac{1}{2}e^{j\frac{\pi}{3}}\right)\left(Z - \frac{1}{2}e^{-j\frac{\pi}{3}}\right)}$$

> **Question #1: Đánh giá hình học $X(e^{j\pi/4})$ trên mặt phẳng $Z$**
>
> Tính độ lớn $|X(e^{j\pi/4})|$ và pha $\arg[X(e^{j\pi/4})]$ bằng phương pháp vectơ hình học cực – không (vẽ minh họa trên mặt phẳng $Z$).

> **Answer #1: Đánh giá hình học $X(e^{j\pi/4})$ trên mặt phẳng $Z$**
>
> Xác định các điểm đặc biệt và điểm cần đánh giá $Z = e^{j\pi/4}$:
>
> - Điểm không: $Z_0 = 2e^{j\pi/6}$.
> - Điểm cực: $Z_{p1} = \frac{1}{2}e^{j\pi/3}$, $Z_{p2} = \frac{1}{2}e^{-j\pi/3}$.
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 320 245" width="320" height="245">
>   <g stroke="currentColor" fill="none">
>     <circle cx="130" cy="125" r="70" stroke-width="1.3" stroke-dasharray="4,3"/>
>     <line x1="25" y1="125" x2="295" y2="125" stroke-width="1.3"/>
>     <polygon points="295,125 287,121 287,129" fill="currentColor" stroke="none"/>
>     <line x1="130" y1="225" x2="130" y2="15" stroke-width="1.3"/>
>     <polygon points="130,15 126,23 134,23" fill="currentColor" stroke="none"/>
>     <line x1="251.2" y1="55" x2="179.5" y2="75.5" stroke-width="1.6"/>
>     <line x1="147.5" y1="94.7" x2="179.5" y2="75.5" stroke-width="1.6"/>
>     <line x1="147.5" y1="155.3" x2="179.5" y2="75.5" stroke-width="1.6"/>
>     <circle cx="251.2" cy="55" r="4.5" stroke-width="1.8"/>
>     <circle cx="179.5" cy="75.5" r="3.5" fill="currentColor"/>
>     <line x1="143.5" y1="90.7" x2="151.5" y2="98.7" stroke-width="2"/>
>     <line x1="151.5" y1="90.7" x2="143.5" y2="98.7" stroke-width="2"/>
>     <line x1="143.5" y1="151.3" x2="151.5" y2="159.3" stroke-width="2"/>
>     <line x1="151.5" y1="151.3" x2="143.5" y2="159.3" stroke-width="2"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="11">
>     <text x="275" y="143">Re[Z]</text>
>     <text x="138" y="25">Im[Z]</text>
>     <text x="186" y="88">e^(jπ/4)</text>
>     <text x="234" y="42">Z₀ = 2e^(jπ/6)</text>
>     <text x="90" y="90">Zₚ₁</text>
>     <text x="155" y="166">Zₚ₂</text>
>     <text x="213" y="59">v₀</text>
>     <text x="156" y="79">u₁</text>
>     <text x="167" y="122">u₂</text>
>   </g>
> </svg>
>
> Tính độ dài và góc của ba vectơ hướng từ cực/không đến $Z = e^{j\pi/4}$ (bằng định lý cosin):
>
> - $v_0 = e^{j\pi/4} - 2e^{j\pi/6}$: $|v_0| = \sqrt{1^2 + 2^2 - 4\cos(\pi/12)} \approx 1{,}0660$, $\psi_0 \approx -164{,}05^\circ$ ($-2{,}8632$ rad).
> - $u_1 = e^{j\pi/4} - \frac{1}{2}e^{j\pi/3}$: $|u_1| = \sqrt{1^2 + \frac{1}{4} - \cos(\pi/12)} \approx 0{,}5330$, $\phi_1 \approx 30{,}95^\circ$ ($0{,}5401$ rad). *(Nhận xét: hai tam giác đồng dạng tỉ lệ $2$ nên $|v_0| = 2|u_1|$ chính xác!)*
> - $u_2 = e^{j\pi/4} - \frac{1}{2}e^{-j\pi/3}$: $|u_2| = \sqrt{1^2 + \frac{1}{4} - \cos(7\pi/12)} \approx 1{,}2283$, $\phi_2 \approx 68{,}15^\circ$ ($1{,}1895$ rad).
>
> Áp dụng công thức hình học:
>
> $$\left|X(e^{j\pi/4})\right| = 5\,\frac{|v_0|}{|u_1|\cdot|u_2|} = \frac{10}{|u_2|} \approx 8{,}1411$$
>
> $$\arg\left[X(e^{j\pi/4})\right] = \psi_0 - (\phi_1 + \phi_2) \approx -263{,}15^\circ \equiv +96{,}85^\circ \approx 1{,}6903\text{ rad}$$

#### Đề bài

**Bài tập 3.8.** Cho hai dãy $x_1(n) = x_2(n) = \delta(n + 1) + \delta(n) + \delta(n - 1)$. Hãy tính tích chập $x_3(n) = x_1(n) * x_2(n)$ thông qua biến đổi Fourier và nêu biểu thức phổ $X_1(e^{j\omega})$, $X_2(e^{j\omega})$, $X_3(e^{j\omega})$.

> **Question #1: Tính tích chập $x_3(n) = x_1(n) * x_2(n)$ qua biến đổi Fourier**
>
> Tìm $X_1(e^{j\omega})$, $X_2(e^{j\omega})$, $X_3(e^{j\omega})$ và suy ra dãy kết quả $x_3(n)$.

> **Answer #1: Tính tích chập $x_3(n) = x_1(n) * x_2(n)$ qua biến đổi Fourier**
>
> Tìm biến đổi Fourier của $x_1(n)$ và $x_2(n)$:
>
> $$X_1(e^{j\omega}) = X_2(e^{j\omega}) = e^{j\omega} + 1 + e^{-j\omega} = 1 + 2\cos\omega$$
>
> Áp dụng định lý tích chập trong miền tần số $X_3(e^{j\omega}) = X_1(e^{j\omega})\,X_2(e^{j\omega})$:
>
> $$X_3(e^{j\omega}) = (1 + 2\cos\omega)^2 = (e^{j\omega} + 1 + e^{-j\omega})^2$$
>
> Khai triển đa thức mũ:
>
> $$X_3(e^{j\omega}) = e^{j2\omega} + 2e^{j\omega} + 3 + 2e^{-j\omega} + e^{-j2\omega}$$
>
> Lấy biến đổi Fourier ngược (nhận diện hệ số của $e^{-j\omega n}$):
>
> $$x_3(n) = \delta(n + 2) + 2\delta(n + 1) + 3\delta(n) + 2\delta(n - 1) + \delta(n - 2)$$
>
> Hay dạng dãy số: $x_3(n) = \{1, 2, 3, 2, 1\}$ tại $n = -2, -1, 0, 1, 2$ (và bằng $0$ với $n$ còn lại).

#### Đề bài

**Bài tập 3.21.** Chứng minh rằng với tín hiệu nhân quả ($x(n) = 0$ khi $n < 0$) có biến đổi Fourier $X(e^{j\omega}) = \sum_{n=0}^{\infty} x(n)\,e^{-j\omega n}$ *(lưu ý lỗi in trong sách: đề in thiếu dấu trừ ở mũ $e^{j\omega n}$)*, thì ta có quan hệ:

$$X(Z) = \frac{1}{2\pi}\int_{-\pi}^{\pi} X(e^{j\omega})\,\frac{Z}{Z - e^{j\omega}}\,d\omega, \qquad |Z| > 1$$

> **Question #1: Chứng minh công thức tích phân tính $X(Z)$ từ $X(e^{j\omega})$**
>
> Trình bày các bước chứng minh $X(Z) = \frac{1}{2\pi}\int_{-\pi}^{\pi} X(e^{j\omega})\frac{Z}{Z - e^{j\omega}}\,d\omega$ với $|Z| > 1$.

> **Answer #1: Chứng minh công thức tích phân tính $X(Z)$ từ $X(e^{j\omega})$**
>
> Vì $x(n) = 0$ với $n < 0$, biến đổi $Z$ là:
>
> $$X(Z) = \sum_{n=0}^{\infty} x(n)\,Z^{-n}$$
>
> Thay công thức biến đổi Fourier ngược $x(n) = \dfrac{1}{2\pi}\int_{-\pi}^{\pi} X(e^{j\omega})\,e^{j\omega n}\,d\omega$:
>
> $$X(Z) = \sum_{n=0}^{\infty}\left[\frac{1}{2\pi}\int_{-\pi}^{\pi} X(e^{j\omega})\,e^{j\omega n}\,d\omega\right] Z^{-n}$$
>
> Hoán đổi thứ tự lấy tổng và tích phân:
>
> $$X(Z) = \frac{1}{2\pi}\int_{-\pi}^{\pi} X(e^{j\omega})\left[\sum_{n=0}^{\infty} \left(e^{j\omega}Z^{-1}\right)^n\right] d\omega$$
>
> Khi $|Z| > 1$, ta có $|e^{j\omega}Z^{-1}| = |Z|^{-1} < 1$, nên cấp số nhân hội tụ đều về $\dfrac{1}{1 - e^{j\omega}Z^{-1}} = \dfrac{Z}{Z - e^{j\omega}}$. Suy ra:
>
> $$X(Z) = \frac{1}{2\pi}\int_{-\pi}^{\pi} X(e^{j\omega})\,\frac{Z}{Z - e^{j\omega}}\,d\omega \qquad (|Z| > 1)$$

#### Đề bài

**Bài tập 3.22.** Cho tín hiệu tương tự $x_a(t)$ được lấy mẫu với chu kỳ $T_s$, biến đổi Fourier của $x_a(t)$ là $X_a(\omega_a)$. Hãy chứng minh rằng:

$$\sum_{n=0}^{\infty} x(nT_s)\,Z^{-n} = \frac{1}{2\pi}\int_{-\infty}^{\infty} X_a(\omega_a)\,\frac{Z}{Z - e^{j\omega_a T_s}}\,d\omega_a, \qquad |Z| > 1$$

> **Question #1: Chứng minh quan hệ giữa biến đổi $Z$ của dãy lấy mẫu và phổ tương tự $X_a(\omega_a)$**
>
> Trình bày chứng minh công thức $\sum_{n=0}^{\infty} x(nT_s)Z^{-n} = \frac{1}{2\pi}\int_{-\infty}^{\infty} X_a(\omega_a)\frac{Z}{Z - e^{j\omega_a T_s}}\,d\omega_a$ với $|Z| > 1$.

> **Answer #1: Chứng minh quan hệ giữa biến đổi $Z$ của dãy lấy mẫu và phổ tương tự $X_a(\omega_a)$**
>
> Từ công thức biến đổi Fourier ngược liên tục tại thời điểm lấy mẫu $t = nT_s$:
>
> $$x(nT_s) = \frac{1}{2\pi}\int_{-\infty}^{\infty} X_a(\omega_a)\,e^{j\omega_a n T_s}\,d\omega_a$$
>
> Thay vào tổng biến đổi $Z$ một phía rồi hoán đổi tổng và tích phân:
>
> $$\sum_{n=0}^{\infty} x(nT_s)\,Z^{-n} = \frac{1}{2\pi}\int_{-\infty}^{\infty} X_a(\omega_a)\left[\sum_{n=0}^{\infty} \left(e^{j\omega_a T_s}Z^{-1}\right)^n\right] d\omega_a$$
>
> Vì $|e^{j\omega_a T_s}Z^{-1}| = |Z|^{-1} < 1$ khi $|Z| > 1$, cấp số nhân hội tụ về $\dfrac{1}{1 - e^{j\omega_a T_s}Z^{-1}} = \dfrac{Z}{Z - e^{j\omega_a T_s}}$. Vậy:
>
> $$\sum_{n=0}^{\infty} x(nT_s)\,Z^{-n} = \frac{1}{2\pi}\int_{-\infty}^{\infty} X_a(\omega_a)\,\frac{Z}{Z - e^{j\omega_a T_s}}\,d\omega_a \qquad (|Z| > 1)$$

#### Đề bài

**Bài tập 3.23.** Cho tín hiệu rời rạc $x(n) = u(n)\,e^{-j\alpha n}\sin(\omega n)$. Hãy tìm biến đổi $Z$ của nó.

> **Question #1: Biến đổi $Z$ của $x(n) = u(n)\,e^{-j\alpha n}\sin(\omega n)$**
>
> Tính $X(Z)$ và miền hội tụ của $x(n) = u(n)\,e^{-j\alpha n}\sin(\omega n)$.

> **Answer #1: Biến đổi $Z$ của $x(n) = u(n)\,e^{-j\alpha n}\sin(\omega n)$**
>
> Xuất phát từ cặp biến đổi cơ bản (với $|Z| > 1$):
>
> $$ZT\left[\sin(\omega n)\,u(n)\right] = \frac{\sin(\omega)\,Z^{-1}}{1 - 2\cos(\omega)\,Z^{-1} + Z^{-2}} = \frac{Z\sin\omega}{Z^2 - 2Z\cos\omega + 1}$$
>
> Áp dụng tính chất dịch trong miền $Z$: $a^n x_0(n) \leftrightarrow X_0(a^{-1}Z)$ với $a = e^{-j\alpha}$ (tức thay $Z^{-1}$ bởi $e^{-j\alpha}Z^{-1}$):
>
> $$X(Z) = \frac{e^{-j\alpha}\sin(\omega)\,Z^{-1}}{1 - 2e^{-j\alpha}\cos(\omega)\,Z^{-1} + e^{-j2\alpha}Z^{-2}} = \frac{e^{-j\alpha}\sin(\omega)\,Z}{Z^2 - 2e^{-j\alpha}\cos(\omega)\,Z + e^{-j2\alpha}}$$
>
> Miền hội tụ: $|Z| > |e^{-j\alpha}|$ (với $\alpha$ thực thì $|Z| > 1$).

#### Đề bài

**Bài tập 3.26.** Giả sử tín hiệu $x(n)$ có biến đổi Fourier là $X(e^{j\omega})$. Hãy xác định tín hiệu có biến đổi Fourier dạng $X(e^{j(\omega - \omega_0)})$ ($\omega_0$ là hằng số).

> **Question #1: Tìm tín hiệu có phổ bị dịch tần số $X(e^{j(\omega - \omega_0)})$**
>
> Tìm biểu thức $y(n) = IFT[X(e^{j(\omega - \omega_0)})]$ theo $x(n)$.

> **Answer #1: Tìm tín hiệu có phổ bị dịch tần số $X(e^{j(\omega - \omega_0)})$**
>
> Áp dụng biến đổi Fourier ngược:
>
> $$y(n) = \frac{1}{2\pi}\int_{-\pi}^{\pi} X(e^{j(\omega - \omega_0)})\,e^{j\omega n}\,d\omega$$
>
> Đổi biến $u = \omega - \omega_0$ (nhờ tính tuần hoàn chu kỳ $2\pi$ của $X(e^{ju})e^{jun}$):
>
> $$y(n) = e^{j\omega_0 n}\cdot\frac{1}{2\pi}\int_{-\pi}^{\pi} X(e^{ju})\,e^{jun}\,du = e^{j\omega_0 n}\,x(n)$$
>
> **Kết luận:** $y(n) = e^{j\omega_0 n}\,x(n)$ (tính chất dịch tần số / điều chế phức).


### Dạng 2: Đáp ứng tần số, phổ biên độ – pha và đáp ứng trạng thái xác lập

#### Đề bài

**Bài tập 3.9.** Cho đáp ứng xung của một hệ thống tuyến tính bất biến:

$$h(n) = \begin{cases} \left(\dfrac{1}{2}\right)^n & n \ge 0 \\ 0 & n < 0 \end{cases}$$

Dựa vào cách biểu diễn hệ thống trong miền tần số $\omega$, hãy tìm đáp ứng ra của hệ thống ứng với hai kích thích sau (với mọi $n$):

- a) $x(n) = A\,e^{j\frac{\pi}{2}n}$
- b) $x(n) = 10 + 5\sin\left(\dfrac{\pi}{2}n\right) + 20\cos(\pi n)$

> **Question #1: Câu a (Đáp ứng ra với $x(n) = A\,e^{j\frac{\pi}{2}n}$)**
>
> Tìm đáp ứng tần số $H(e^{j\omega})$ và đáp ứng ra $y(n)$ của hệ thống với $x(n) = A\,e^{j\frac{\pi}{2}n}$.

> **Answer #1: Câu a (Đáp ứng ra với $x(n) = A\,e^{j\frac{\pi}{2}n}$)**
>
> Đáp ứng tần số của hệ thống:
>
> $$H(e^{j\omega}) = \sum_{n=0}^{\infty} \left(\frac{1}{2}e^{-j\omega}\right)^n = \frac{1}{1 - \frac{1}{2}e^{-j\omega}}$$
>
> Tại tần số $\omega = \dfrac{\pi}{2}$ (lưu ý $e^{-j\pi/2} = -j$):
>
> $$H\left(e^{j\frac{\pi}{2}}\right) = \frac{1}{1 + j\frac{1}{2}} = \frac{2}{\sqrt{5}}\,e^{-j\arctan\frac{1}{2}}$$
>
> Vì $e^{j\omega n}$ là hàm riêng của hệ LTI ($y(n) = H(e^{j\omega})x(n)$):
>
> $$y(n) = \frac{2A}{\sqrt{5}}\,e^{j\left(\frac{\pi}{2}n - \arctan\frac{1}{2}\right)}$$

> **Question #2: Câu b (Đáp ứng ra với tổ hợp DC, sin và cos)**
>
> Tìm đáp ứng ra $y(n)$ với $x(n) = 10 + 5\sin\left(\frac{\pi}{2}n\right) + 20\cos(\pi n)$ ($\forall n$).

> **Answer #2: Câu b (Đáp ứng ra với tổ hợp DC, sin và cos)**
>
> Áp dụng nguyên lý chồng chất, tính $H(e^{j\omega})$ tại ba tần số thành phần:
>
> - $\omega = 0$: $H(e^{j0}) = \dfrac{1}{1 - \frac{1}{2}} = 2$.
> - $\omega = \dfrac{\pi}{2}$: $H(e^{j\pi/2}) = \dfrac{2}{\sqrt{5}}\,e^{-j\arctan\frac{1}{2}}$.
> - $\omega = \pi$ ($e^{-j\pi} = -1$): $H(e^{j\pi}) = \dfrac{1}{1 + \frac{1}{2}} = \dfrac{2}{3}$.
>
> Đáp ứng ra ở trạng thái xác lập:
>
> $$\begin{aligned} y(n) &= 10\cdot 2 + 5\cdot\frac{2}{\sqrt{5}}\sin\left(\frac{\pi}{2}n - \arctan\frac{1}{2}\right) + 20\cdot\frac{2}{3}\cos(\pi n) \\ &= 20 + 2\sqrt{5}\sin\left(\frac{\pi}{2}n - \arctan\frac{1}{2}\right) + \frac{40}{3}\cos(\pi n) \end{aligned}$$

#### Đề bài

**Bài tập 3.10.** Cho phương trình sai phân tuyến tính hệ số hằng:

$$y(n) = \frac{1}{3}\left[x(n + 1) + x(n) + x(n - 1)\right]$$

Hãy tìm $H(e^{j\omega})$, $A(e^{j\omega})$, $\theta(\omega)$, $|H(e^{j\omega})|$ và $\varphi(\omega)$.

> **Question #1: Đáp ứng tần số, biên độ và pha của bộ lọc trung bình trượt 3 điểm đối xứng**
>
> Tìm $H(e^{j\omega})$, $A(e^{j\omega})$, $\theta(\omega)$, $|H(e^{j\omega})|$ và $\varphi(\omega)$ trên chu kỳ chính $[-\pi, \pi]$.

> **Answer #1: Đáp ứng tần số, biên độ và pha của bộ lọc trung bình trượt 3 điểm đối xứng**
>
> Đáp ứng xung là $h(n) = \frac{1}{3}[\delta(n+1) + \delta(n) + \delta(n-1)]$. Chuyển sang miền tần số:
>
> $$H(e^{j\omega}) = \frac{1}{3}\left(e^{j\omega} + 1 + e^{-j\omega}\right) = \frac{1 + 2\cos\omega}{3}$$
>
> Theo quy ước giáo trình:
>
> - **Hàm biên độ thực:** $A(e^{j\omega}) = \dfrac{1 + 2\cos\omega}{3}$. (Bằng $1$ tại $\omega = 0$, bằng $0$ tại $\omega = \pm\frac{2\pi}{3}$, bằng $-\frac{1}{3}$ tại $\omega = \pm\pi$.)
> - **Pha tuyến tính liên tục:** $\theta(\omega) = 0$.
> - **Phổ biên độ không âm:** $|H(e^{j\omega})| = \left|\dfrac{1 + 2\cos\omega}{3}\right|$.
> - **Phổ pha (trên $[-\pi, \pi]$):**
>
> $$\varphi(\omega) = \begin{cases} 0 & |\omega| < \dfrac{2\pi}{3} \\ \pm\pi & \dfrac{2\pi}{3} < |\omega| \le \pi \end{cases}$$

#### Đề bài

**Bài tập 3.11.** Cho phương trình sai phân tuyến tính hệ số hằng:

$$y(n) = \frac{1}{4}\,x(n) + \frac{1}{2}\,x(n - 1) + \frac{1}{4}\,x(n - 2)$$

Hãy tìm $H(e^{j\omega})$, $A(e^{j\omega})$, $\theta(\omega)$, $|H(e^{j\omega})|$ và $\varphi(\omega)$.

> **Question #1: Đáp ứng tần số, biên độ và pha của bộ lọc FIR $\left\{\frac{1}{4}, \frac{1}{2}, \frac{1}{4}\right\}$**
>
> Tìm $H(e^{j\omega})$, $A(e^{j\omega})$, $\theta(\omega)$, $|H(e^{j\omega})|$ và $\varphi(\omega)$ trên $[-\pi, \pi]$.

> **Answer #1: Đáp ứng tần số, biên độ và pha của bộ lọc FIR $\left\{\frac{1}{4}, \frac{1}{2}, \frac{1}{4}\right\}$**
>
> Chuyển sang miền tần số và đặt nhân tử $e^{-j\omega}$ ra ngoài:
>
> $$H(e^{j\omega}) = \frac{1}{4} + \frac{1}{2}e^{-j\omega} + \frac{1}{4}e^{-j2\omega} = e^{-j\omega}\left(\frac{1}{2} + \frac{e^{j\omega} + e^{-j\omega}}{4}\right) = e^{-j\omega}\,\frac{1 + \cos\omega}{2} = e^{-j\omega}\cos^2\left(\frac{\omega}{2}\right)$$
>
> Vì $\cos^2\left(\frac{\omega}{2}\right) \ge 0$ với mọi $\omega$ (không bao giờ đổi dấu):
>
> - **Hàm biên độ thực và phổ biên độ:** $A(e^{j\omega}) = |H(e^{j\omega})| = \cos^2\left(\dfrac{\omega}{2}\right) = \dfrac{1 + \cos\omega}{2}$.
> - **Pha tuyến tính và phổ pha (trên $[-\pi, \pi]$):** $\theta(\omega) = \varphi(\omega) = -\omega$ (không có bước nhảy pha $\pi$).

#### Đề bài

**Bài tập 3.24.** Hãy xác định đáp ứng tần số $H(e^{j\omega})$ của hệ thống có đáp ứng xung sau (với $N$ chẵn):

$$h(n) = \text{rect}_N\left(n + \frac{N}{2}\right)$$

> **Question #1: Đáp ứng tần số của dãy chữ nhật dịch trái $h(n) = \text{rect}_N(n + N/2)$**
>
> Tính $H(e^{j\omega})$ cho $h(n) = \text{rect}_N\left(n + \frac{N}{2}\right)$ với $N$ chẵn.

> **Answer #1: Đáp ứng tần số của dãy chữ nhật dịch trái $h(n) = \text{rect}_N(n + N/2)$**
>
> Điều kiện khác $0$: $0 \le n + \frac{N}{2} \le N - 1 \iff -\frac{N}{2} \le n \le \frac{N}{2} - 1$.
>
> Sử dụng cặp cơ bản $FT[\text{rect}_N(n)] = e^{-j(N-1)\frac{\omega}{2}}\dfrac{\sin(\omega N/2)}{\sin(\omega/2)}$ kết hợp tính chất dịch trái $\frac{N}{2}$ mẫu (nhân thêm $e^{j\frac{N}{2}\omega}$):
>
> $$H(e^{j\omega}) = e^{j\frac{N}{2}\omega}\cdot e^{-j(N-1)\frac{\omega}{2}}\,\frac{\sin\left(\frac{\omega N}{2}\right)}{\sin\left(\frac{\omega}{2}\right)} = e^{j\frac{\omega}{2}}\,\frac{\sin\left(\frac{\omega N}{2}\right)}{\sin\left(\frac{\omega}{2}\right)}$$
>
> *(Tại $\omega = 2k\pi$: $H(e^{j2k\pi}) = N$.)*

#### Đề bài

**Bài tập 3.25.** Cho đáp ứng xung của một hệ thống tuyến tính bất biến:

$$h(n) = \delta(n) + 2\,e^{-3n}u(n)$$

- a) Hãy tìm đáp ứng tần số $H(e^{j\omega})$ của hệ thống.
- b) Hãy tìm đáp ứng ra $y(n)$ của hệ thống ứng với kích thích $x(n) = 4\cos^2(2n)$.

> **Question #1: Câu a (Tìm đáp ứng tần số $H(e^{j\omega})$)**
>
> Tính đáp ứng tần số $H(e^{j\omega})$ của hệ $h(n) = \delta(n) + 2e^{-3n}u(n)$.

> **Answer #1: Câu a (Tìm đáp ứng tần số $H(e^{j\omega})$)**
>
> Vì $|e^{-3}| < 1$ nên hệ ổn định và đáp ứng tần số tồn tại:
>
> $$H(e^{j\omega}) = 1 + 2\sum_{n=0}^{\infty} \left(e^{-3}e^{-j\omega}\right)^n = 1 + \frac{2}{1 - e^{-3}e^{-j\omega}} = \frac{3 - e^{-3}e^{-j\omega}}{1 - e^{-3}e^{-j\omega}}$$

> **Question #2: Câu b (Đáp ứng ra với $x(n) = 4\cos^2(2n)$)**
>
> Tìm đáp ứng ra xác lập $y(n)$ khi kích thích vào là $x(n) = 4\cos^2(2n)$.

> **Answer #2: Câu b (Đáp ứng ra với $x(n) = 4\cos^2(2n)$)**
>
> Hạ bậc lượng giác:
>
> $$x(n) = 4\cdot\frac{1 + \cos(4n)}{2} = 2 + 2\cos(4n)$$
>
> Tính $H(e^{j\omega})$ tại hai tần số $\omega = 0$ và $\omega = 4$:
>
> - Tại $\omega = 0$: $H(e^{j0}) = \dfrac{3 - e^{-3}}{1 - e^{-3}} \approx 3{,}1048$.
> - Tại $\omega = 4$: $H(e^{j4}) = \dfrac{3 - e^{-3}e^{-j4}}{1 - e^{-3}e^{-j4}} \approx 2{,}9352\,e^{j\,0{,}0241}$.
>
> Đáp ứng ra ở trạng thái xác lập:
>
> $$y(n) = 2\left(\frac{3 - e^{-3}}{1 - e^{-3}}\right) + 2\left|H(e^{j4})\right|\cos\left(4n + \arg[H(e^{j4})]\right)$$
>
> Xấp xỉ số:
>
> $$y(n) \approx 6{,}2096 + 5{,}8704\cos(4n + 0{,}0241)$$

#### Đề bài

**Bài tập 3.27.** Hãy xác định đáp ứng tần số $H(e^{j\omega})$ và phổ biên độ $|H(e^{j\omega})|$ của hệ thống tuyến tính bất biến mô tả bởi phương trình sai phân (bộ lọc lược):

$$y(n) = x(n) - x(n - N) \qquad (N \text{ nguyên dương})$$

> **Question #1: Đáp ứng tần số và biên độ của bộ lọc lược $y(n) = x(n) - x(n - N)$**
>
> Tìm $H(e^{j\omega})$, $|H(e^{j\omega})|$ và các vị trí cực tiểu/cực đại của $|H(e^{j\omega})|$.

> **Answer #1: Đáp ứng tần số và biên độ của bộ lọc lược $y(n) = x(n) - x(n - N)$**
>
> Chuyển sang miền tần số:
>
> $$H(e^{j\omega}) = 1 - e^{-j\omega N} = e^{-j\frac{\omega N}{2}}\left(e^{j\frac{\omega N}{2}} - e^{-j\frac{\omega N}{2}}\right) = 2j\,e^{-j\frac{\omega N}{2}}\sin\left(\frac{\omega N}{2}\right)$$
>
> Thay $j = e^{j\pi/2}$:
>
> $$H(e^{j\omega}) = 2\sin\left(\frac{\omega N}{2}\right) e^{j\left(\frac{\pi}{2} - \frac{\omega N}{2}\right)}$$
>
> Phổ biên độ:
>
> $$\left|H(e^{j\omega})\right| = 2\left|\sin\left(\frac{\omega N}{2}\right)\right|$$
>
> - **Điểm không (triệt tiêu):** $|H(e^{j\omega})| = 0$ tại $\omega = \dfrac{2k\pi}{N}$ ($k \in \mathbb{Z}$).
> - **Cực đại:** $|H(e^{j\omega})| = 2$ tại $\omega = \dfrac{(2k + 1)\pi}{N}$ ($k \in \mathbb{Z}$).

#### Đề bài

**Bài tập 3.28.** Cho phổ của tín hiệu $x(n)$:

$$X(e^{j\omega}) = \cos(2\omega)\,e^{-j\frac{\omega}{3}}$$

Hãy biểu diễn phổ này dưới dạng phần thực/phần ảo, dạng $A(e^{j\omega}), \theta(\omega)$ và dạng $|X(e^{j\omega})|, \varphi(\omega)$.

> **Question #1: Ba dạng biểu diễn của $X(e^{j\omega}) = \cos(2\omega)\,e^{-j\frac{\omega}{3}}$**
>
> Viết phần thực, phần ảo, $A(e^{j\omega})$, $\theta(\omega)$, $|X(e^{j\omega})|$ và $\varphi(\omega)$ trên $[-\pi, \pi]$.

> **Answer #1: Ba dạng biểu diễn của $X(e^{j\omega}) = \cos(2\omega)\,e^{-j\frac{\omega}{3}}$**
>
> **1. Phần thực, phần ảo:**
>
> $$\text{Re}[X(e^{j\omega})] = \cos(2\omega)\cos\left(\frac{\omega}{3}\right), \qquad \text{Im}[X(e^{j\omega})] = -\cos(2\omega)\sin\left(\frac{\omega}{3}\right)$$
>
> **2. Dạng biên độ thực và pha tuyến tính liên tục:**
>
> $$A(e^{j\omega}) = \cos(2\omega), \qquad \theta(\omega) = -\frac{\omega}{3}$$
>
> **3. Dạng phổ biên độ không âm và phổ pha (trên $[-\pi, \pi]$):**
>
> $$\left|X(e^{j\omega})\right| = |\cos(2\omega)|, \qquad \varphi(\omega) = -\frac{\omega}{3} + \arg[\cos(2\omega)]$$
>
> Trong đó $\arg[\cos(2\omega)] = 0$ khi $\cos(2\omega) \ge 0$ (tức $|\omega| \le \frac{\pi}{4}$ hoặc $\frac{3\pi}{4} \le |\omega| \le \pi$), và bằng $\pm\pi$ khi $\cos(2\omega) < 0$ (tức $\frac{\pi}{4} < |\omega| < \frac{3\pi}{4}$). Do đó pha $\varphi(\omega)$ có bước nhảy $\pi$ tại $\omega = \pm\frac{\pi}{4}, \pm\frac{3\pi}{4}$.

#### Đề bài

**Bài tập 3.29.** Cho phổ của tín hiệu $x(n)$:

$$X(e^{j\omega}) = \sin(4\omega)\,e^{-j2\omega}$$

Hãy biểu diễn phổ này dưới dạng phần thực/phần ảo, dạng $A(e^{j\omega}), \theta(\omega)$ và dạng $|X(e^{j\omega})|, \varphi(\omega)$.

> **Question #1: Ba dạng biểu diễn của $X(e^{j\omega}) = \sin(4\omega)\,e^{-j2\omega}$**
>
> Viết phần thực, phần ảo, $A(e^{j\omega})$, $\theta(\omega)$, $|X(e^{j\omega})|$ và $\varphi(\omega)$ trên $[-\pi, \pi]$.

> **Answer #1: Ba dạng biểu diễn của $X(e^{j\omega}) = \sin(4\omega)\,e^{-j2\omega}$**
>
> **1. Phần thực, phần ảo:**
>
> $$\text{Re}[X(e^{j\omega})] = \sin(4\omega)\cos(2\omega), \qquad \text{Im}[X(e^{j\omega})] = -\sin(4\omega)\sin(2\omega)$$
>
> **2. Dạng biên độ thực và pha tuyến tính liên tục:**
>
> $$A(e^{j\omega}) = \sin(4\omega), \qquad \theta(\omega) = -2\omega$$
>
> **3. Dạng phổ biên độ không âm và phổ pha (trên $[-\pi, \pi]$):**
>
> $$\left|X(e^{j\omega})\right| = |\sin(4\omega)|, \qquad \varphi(\omega) = -2\omega + \arg[\sin(4\omega)]$$
>
> Trong đó $\arg[\sin(4\omega)] = 0$ khi $\sin(4\omega) \ge 0$ và bằng $\pm\pi$ khi $\sin(4\omega) < 0$. Trên $[-\pi, \pi]$, hàm $\sin(4\omega)$ đổi dấu (và $\varphi(\omega)$ nhảy $\pi$) tại $\omega = \dfrac{k\pi}{4}$ với $k \in \{-3, -2, -1, 0, 1, 2, 3\}$.


### Dạng 3: Các bộ lọc số lý tưởng, bộ vi phân và bộ biến đổi Hilbert

#### Đề bài

**Bài tập 3.13.** Cho bộ lọc số thông thấp lý tưởng có đáp ứng tần số:

$$H(e^{j\omega}) = \begin{cases} e^{-j4\omega} & |\omega| \le \omega_c \\ 0 & \omega \text{ còn lại} \end{cases}$$

Hãy tìm đáp ứng xung $h(n)$ (và nêu dạng cụ thể khi $\omega_c = \frac{\pi}{2}$ và $\omega_c = \frac{\pi}{4}$).

> **Question #1: Đáp ứng xung của bộ lọc thông thấp lý tưởng có trễ $\alpha = 4$**
>
> Tìm $h(n)$ theo $\omega_c$ và rút gọn cho hai trường hợp $\omega_c = \frac{\pi}{2}$ và $\omega_c = \frac{\pi}{4}$.

> **Answer #1: Đáp ứng xung của bộ lọc thông thấp lý tưởng có trễ $\alpha = 4$**
>
> Áp dụng biến đổi Fourier ngược trên $[-\pi, \pi]$:
>
> $$h(n) = \frac{1}{2\pi}\int_{-\omega_c}^{\omega_c} e^{-j4\omega}e^{j\omega n}\,d\omega = \frac{1}{2\pi}\int_{-\omega_c}^{\omega_c} e^{j\omega(n - 4)}\,d\omega$$
>
> - **Với $n = 4$:** $h(4) = \dfrac{1}{2\pi}\cdot 2\omega_c = \dfrac{\omega_c}{\pi}$.
> - **Với $n \ne 4$:**
>
> $$h(n) = \frac{1}{2\pi}\left.\frac{e^{j\omega(n-4)}}{j(n-4)}\right|_{-\omega_c}^{\omega_c} = \frac{\sin\left[\omega_c(n - 4)\right]}{\pi(n - 4)}$$
>
> Vậy:
>
> $$h(n) = \begin{cases} \dfrac{\omega_c}{\pi} & n = 4 \\ \dfrac{\sin\left[\omega_c(n - 4)\right]}{\pi(n - 4)} & n \ne 4 \end{cases}$$
>
> Hai trường hợp đặc biệt:
>
> - **$\omega_c = \dfrac{\pi}{2}$:** $h(4) = \dfrac{1}{2}$; $h(n) = \dfrac{\sin\left[\frac{\pi}{2}(n - 4)\right]}{\pi(n - 4)}$ (triệt tiêu tại mọi $n$ chẵn khác $4$; đối xứng quanh $n = 4$).
> - **$\omega_c = \dfrac{\pi}{4}$:** $h(4) = \dfrac{1}{4}$; $h(n) = \dfrac{\sin\left[\frac{\pi}{4}(n - 4)\right]}{\pi(n - 4)}$ (triệt tiêu tại mọi $n = 4 + 4k$ với $k \ne 0$).

#### Đề bài

**Bài tập 3.14.** Cho bộ lọc số thông cao lý tưởng có đáp ứng tần số:

$$H(e^{j\omega}) = \begin{cases} e^{-j3\omega} & \omega_c \le |\omega| \le \pi \\ 0 & |\omega| < \omega_c \end{cases}$$

Hãy tìm đáp ứng xung $h(n)$ (và nêu dạng cụ thể khi $\omega_c = \frac{\pi}{2}$ và $\omega_c = \frac{\pi}{4}$).

> **Question #1: Đáp ứng xung của bộ lọc thông cao lý tưởng có trễ $\alpha = 3$**
>
> Tìm $h(n)$ theo $\omega_c$ và rút gọn cho hai trường hợp $\omega_c = \frac{\pi}{2}$ và $\omega_c = \frac{\pi}{4}$.

> **Answer #1: Đáp ứng xung của bộ lọc thông cao lý tưởng có trễ $\alpha = 3$**
>
> Biểu diễn $H(e^{j\omega})$ qua bộ lọc toàn thông $e^{-j3\omega}$ trừ bộ lọc thông thấp $H_{LP}(e^{j\omega})$ có cùng trễ $3$:
>
> $$H(e^{j\omega}) = e^{-j3\omega} - H_{LP}(e^{j\omega})$$
>
> Lấy biến đổi Fourier ngược:
>
> $$h(n) = \delta(n - 3) - \frac{\sin\left[\omega_c(n - 3)\right]}{\pi(n - 3)} = \begin{cases} 1 - \dfrac{\omega_c}{\pi} & n = 3 \\ -\dfrac{\sin\left[\omega_c(n - 3)\right]}{\pi(n - 3)} & n \ne 3 \end{cases}$$
>
> Hai trường hợp đặc biệt:
>
> - **$\omega_c = \dfrac{\pi}{2}$:** $h(3) = \dfrac{1}{2}$; $h(n) = -\dfrac{\sin\left[\frac{\pi}{2}(n - 3)\right]}{\pi(n - 3)}$ với $n \ne 3$ (bằng $0$ khi $n$ lẻ khác $3$).
> - **$\omega_c = \dfrac{\pi}{4}$:** $h(3) = \dfrac{3}{4}$; $h(n) = -\dfrac{\sin\left[\frac{\pi}{4}(n - 3)\right]}{\pi(n - 3)}$ với $n \ne 3$ (bằng $0$ khi $n = 3 + 4k, k \ne 0$).

#### Đề bài

**Bài tập 3.15.** Cho bộ lọc số thông dải lý tưởng có đáp ứng tần số *(lưu ý lỗi in trong sách: đề in ngược cận $\omega_{c2} \le |\omega| \le \omega_{c1}$ nhưng ngay sau đó đặt $\omega_{c2} - \omega_{c1} = \Delta\omega$, tức là $\omega_{c1} < \omega_{c2}$)*:

$$H(e^{j\omega}) = \begin{cases} e^{j\alpha\omega} & \omega_{c1} \le |\omega| \le \omega_{c2} \\ 0 & \omega \text{ còn lại} \end{cases}$$

Đặt $\omega_{c2} - \omega_{c1} = \Delta\omega$ và $\dfrac{\omega_{c2} + \omega_{c1}}{2} = \omega_0$.

- a) Hãy tìm công thức tính gần đúng $h(n)$ khi $\Delta\omega$ rất nhỏ.
- b) Hãy cho nhận xét về loại bộ lọc này.

> **Question #1: Câu a (Công thức chính xác và gần đúng của $h(n)$ khi $\Delta\omega$ rất nhỏ)**
>
> Tìm biểu thức chính xác của $h(n)$ và dạng gần đúng khi độ rộng dải thông $\Delta\omega \ll 1$.

> **Answer #1: Câu a (Công thức chính xác và gần đúng của $h(n)$ khi $\Delta\omega$ rất nhỏ)**
>
> Tính biến đổi Fourier ngược:
>
> $$h(n) = \frac{1}{2\pi}\int_{-\omega_{c2}}^{-\omega_{c1}} e^{j\omega(n + \alpha)}\,d\omega + \frac{1}{2\pi}\int_{\omega_{c1}}^{\omega_{c2}} e^{j\omega(n + \alpha)}\,d\omega$$
>
> $$h(n) = \frac{\sin\left[\omega_{c2}(n + \alpha)\right] - \sin\left[\omega_{c1}(n + \alpha)\right]}{\pi(n + \alpha)}$$
>
> Áp dụng công thức biến đổi hiệu thành tích $\sin A - \sin B = 2\sin\left(\frac{A-B}{2}\right)\cos\left(\frac{A+B}{2}\right)$ với $\omega_{c2} - \omega_{c1} = \Delta\omega$ và $\frac{\omega_{c2} + \omega_{c1}}{2} = \omega_0$:
>
> $$h(n) = \frac{2\sin\left[\frac{\Delta\omega}{2}(n + \alpha)\right]\cos\left[\omega_0(n + \alpha)\right]}{\pi(n + \alpha)}$$
>
> Khi $\Delta\omega$ rất nhỏ (trong vùng $|n + \alpha|$ không quá lớn để $\frac{\Delta\omega}{2}|n + \alpha| \ll 1$), xấp xỉ $\sin u \approx u$:
>
> $$h(n) \approx \frac{2\cdot\frac{\Delta\omega}{2}(n + \alpha)}{\pi(n + \alpha)}\cos\left[\omega_0(n + \alpha)\right] = \frac{\Delta\omega}{\pi}\cos\left[\omega_0(n + \alpha)\right]$$

> **Question #2: Câu b (Nhận xét về bộ lọc thông dải lý tưởng băng hẹp)**
>
> Nêu các nhận xét về hình dạng đáp ứng xung, tính nhân quả và tính ổn định của bộ lọc thông dải lý tưởng khi $\Delta\omega$ rất nhỏ.

> **Answer #2: Câu b (Nhận xét về bộ lọc thông dải lý tưởng băng hẹp)**
>
> - Đáp ứng xung $h(n)$ có dạng **sóng mang cosin tần số $\omega_0$** được điều biên bởi **đường bao $\text{sinc}$** biến thiên chậm.
> - Băng thông $\Delta\omega$ càng hẹp thì biên độ đỉnh $\frac{\Delta\omega}{\pi}$ càng nhỏ và bề rộng thùy chính (tỷ lệ nghịch với $\Delta\omega$) càng trải rộng, xấp xỉ dao động điều hòa $\cos[\omega_0(n + \alpha)]$ trên một miền dài của $n$.
> - Đây là bộ lọc **không thể thực hiện vật lý**: có chiều dài vô hạn về cả hai phía (không nhân quả) và $\sum_{n=-\infty}^{\infty} |h(n)| = \infty$ (không ổn định BIBO).

#### Đề bài

**Bài tập 3.16.** Hãy giải thích vì sao đáp ứng tần số của bộ vi phân lý tưởng pha không có dạng:

$$H(e^{j\omega}) = j\omega, \qquad 0 \le |\omega| \le \pi$$

> **Question #1: Giải thích đáp ứng tần số $H(e^{j\omega}) = j\omega$ của bộ vi phân lý tưởng**
>
> Tại sao bộ vi phân lý tưởng pha không lại có $H(e^{j\omega}) = j\omega$ trên $[-\pi, \pi]$? Lưu ý gì về cụm từ "pha không"?

> **Answer #1: Giải thích đáp ứng tần số $H(e^{j\omega}) = j\omega$ của bộ vi phân lý tưởng**
>
> Xét tín hiệu tương tự giới hạn băng $x_a(t)$ được vi phân lý tưởng $y_a(t) = \dfrac{dx_a(t)}{dt}$. Theo tính chất đạo hàm của biến đổi Fourier liên tục:
>
> $$Y_a(\omega_a) = j\omega_a\,X_a(\omega_a) \implies H_a(\omega_a) = j\omega_a$$
>
> Khi lấy mẫu tín hiệu thỏa mãn định lý Nyquist (không chồng phổ) với chu kỳ chuẩn hóa $T_s = 1$, ta có ánh xạ tần số $\omega = \omega_a T_s = \omega_a$ trên chu kỳ chính $[-\pi, \pi]$:
>
> $$H(e^{j\omega}) = j\omega, \qquad -\pi \le \omega \le \pi$$
>
> và lặp lại tuần hoàn với chu kỳ $2\pi$. *(Ghi chú: cụm từ "pha không" ở đây chỉ bộ lọc **không có độ trễ nhóm tuyến tính** $\alpha = 0$; bản thân thừa số $j$ vẫn tạo dịch pha cố định $+\frac{\pi}{2}$ khi $\omega > 0$ và $-\frac{\pi}{2}$ khi $\omega < 0$.)*

#### Đề bài

**Bài tập 3.17.** Cho đáp ứng tần số của bộ vi phân lý tưởng:

$$H(e^{j\omega}) = j\omega, \qquad 0 \le |\omega| \le \pi$$

Hãy tìm đáp ứng xung $h(n)$.

> **Question #1: Đáp ứng xung $h(n)$ của bộ vi phân lý tưởng**
>
> Tính biến đổi Fourier ngược để tìm đáp ứng xung $h(n)$ của bộ vi phân lý tưởng $H(e^{j\omega}) = j\omega$ ($-\pi \le \omega \le \pi$).

> **Answer #1: Đáp ứng xung $h(n)$ của bộ vi phân lý tưởng**
>
> Áp dụng công thức biến đổi Fourier ngược:
>
> $$h(n) = \frac{1}{2\pi}\int_{-\pi}^{\pi} j\omega\,e^{j\omega n}\,d\omega$$
>
> - **Với $n = 0$:** hàm $j\omega$ là hàm lẻ trên đoạn đối xứng $[-\pi, \pi]$ nên:
>
> $$h(0) = \frac{1}{2\pi}\int_{-\pi}^{\pi} j\omega\,d\omega = 0$$
>
> - **Với $n \ne 0$:** tích phân từng phần (đặt $u = j\omega$, $dv = e^{j\omega n}d\omega \implies du = j\,d\omega$, $v = \dfrac{e^{j\omega n}}{jn}$):
>
> $$h(n) = \frac{1}{2\pi}\left[\left.\frac{\omega\,e^{j\omega n}}{n}\right|_{-\pi}^{\pi} - \frac{1}{n}\int_{-\pi}^{\pi} e^{j\omega n}\,d\omega\right]$$
>
> Tích phân thứ hai bằng $0$ do tính trực giao (BT 3.1). Do đó:
>
> $$h(n) = \frac{1}{2\pi}\cdot\frac{\pi e^{j\pi n} - (-\pi)e^{-j\pi n}}{n} = \frac{\cos(\pi n)}{n} = \frac{(-1)^n}{n}$$
>
> **Kết luận:**
>
> $$h(n) = \begin{cases} 0 & n = 0 \\ \dfrac{(-1)^n}{n} & n \ne 0 \end{cases}$$

#### Đề bài

**Bài tập 3.18.** Cho đáp ứng tần số của bộ biến đổi Hilbert lý tưởng:

$$H(e^{j\omega}) = \begin{cases} -j & 0 < \omega \le \pi \\ j & -\pi \le \omega < 0 \end{cases}$$

Hãy tìm đáp ứng xung $h(n)$ của nó.

> **Question #1: Đáp ứng xung $h(n)$ của bộ biến đổi Hilbert lý tưởng**
>
> Tính biến đổi Fourier ngược để tìm đáp ứng xung $h(n)$ của bộ biến đổi Hilbert lý tưởng.

> **Answer #1: Đáp ứng xung $h(n)$ của bộ biến đổi Hilbert lý tưởng**
>
> Áp dụng công thức biến đổi Fourier ngược:
>
> $$h(n) = \frac{1}{2\pi}\left[\int_{-\pi}^{0} j\,e^{j\omega n}\,d\omega + \int_{0}^{\pi} (-j)\,e^{j\omega n}\,d\omega\right]$$
>
> - **Với $n = 0$:** $h(0) = \dfrac{1}{2\pi}(j\pi - j\pi) = 0$.
> - **Với $n \ne 0$:**
>
> $$h(n) = \frac{1}{2\pi}\left[\left.\frac{e^{j\omega n}}{n}\right|_{-\pi}^{0} - \left.\frac{e^{j\omega n}}{n}\right|_{0}^{\pi}\right] = \frac{1}{2\pi n}\left[(1 - e^{-j\pi n}) - (e^{j\pi n} - 1)\right] = \frac{1 - \cos(\pi n)}{\pi n}$$
>
> Vì $\cos(\pi n) = (-1)^n$:
>
> $$h(n) = \begin{cases} 0 & n \text{ chẵn} \\ \dfrac{2}{\pi n} & n \text{ lẻ} \end{cases}$$

#### Đề bài

**Bài tập 3.30.** Hãy tìm quan hệ giữa đáp ứng xung của bộ lọc số thông thấp lý tưởng và bộ lọc số thông cao lý tưởng (pha không) với cùng tần số cắt $\omega_c = \dfrac{\pi}{2}$.

> **Question #1: Quan hệ giữa $h_{LP}(n)$ và $h_{HP}(n)$ khi $\omega_c = \frac{\pi}{2}$**
>
> Viết cả hai quan hệ giữa $h_{HP}(n)$ và $h_{LP}(n)$ cho cặp bộ lọc thông thấp – thông cao lý tưởng pha không có cùng $\omega_c = \frac{\pi}{2}$.

> **Answer #1: Quan hệ giữa $h_{LP}(n)$ và $h_{HP}(n)$ khi $\omega_c = \frac{\pi}{2}$**
>
> **1. Quan hệ bù (đúng với mọi $\omega_c$):**
>
> $$H_{HP}(e^{j\omega}) = 1 - H_{LP}(e^{j\omega}) \implies h_{HP}(n) = \delta(n) - h_{LP}(n)$$
>
> **2. Quan hệ dịch tần số (đặc biệt chỉ đúng khi $\omega_c = \dfrac{\pi}{2}$):**
>
> Dải thông cao $\frac{\pi}{2} \le |\omega| \le \pi$ trùng khít với dải thông thấp $|\omega| \le \frac{\pi}{2}$ sau khi dịch đi $\pi$ trên trục tần số:
>
> $$H_{HP}(e^{j\omega}) = H_{LP}\left(e^{j(\omega - \pi)}\right)$$
>
> Theo tính chất dịch tần số (BT 3.26) với $\omega_0 = \pi$ ($e^{j\pi n} = (-1)^n$):
>
> $$h_{HP}(n) = (-1)^n\,h_{LP}(n)$$
>
> *(Kiểm chứng: tại $n = 0$, $h_{LP}(0) = h_{HP}(0) = \frac{1}{2}$; tại $n$ chẵn khác $0$, cả hai đều bằng $0$; tại $n$ lẻ, $(-1)^n = -1$ nên $h_{HP}(n) = -h_{LP}(n)$.)*


### Dạng 4: Lấy mẫu, thay đổi tốc độ lấy mẫu và hiện tượng chồng phổ

#### Đề bài

**Bài tập 3.12.** Cho một tín hiệu rời rạc $x(n)$ có biến đổi Fourier:

$$X(e^{j\omega}) = \begin{cases} \ne 0 & |\omega| < \omega_c \\ 0 & \omega_c \le |\omega| \le \pi \end{cases}$$

- a) Với $x_1(n) = x(nM)$ ($M$ nguyên dương), hãy tìm $X_1(Z)$ theo $X(Z)$ (và $X_1(e^{j\omega})$ theo $X(e^{j\omega})$).
- b) Với $\omega_c = \dfrac{\pi}{M}$ và $X(e^{j\omega})$ có dạng như Hình BT 3.12 dưới đây, hãy vẽ $X_1(e^{j\omega})$, sau đó tiếp tục vẽ $X_2(e^{j\omega})$ của $x_2(n) = x_1(n/L)$ ($L$ nguyên dương, chèn $L - 1$ mẫu $0$).

<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 460 135" width="460" height="135">
  <g stroke="currentColor" fill="none" stroke-width="1.4">
    <line x1="25" y1="102" x2="435" y2="102"/>
    <polygon points="435,102 427,98 427,106" fill="currentColor" stroke="none"/>
    <line x1="225" y1="118" x2="225" y2="14"/>
    <polygon points="225,14 221,22 229,22" fill="currentColor" stroke="none"/>
    <polyline points="150,102 185,54 225,38 265,54 300,102" stroke-width="1.8"/>
    <line x1="85" y1="98" x2="85" y2="106"/>
    <line x1="365" y1="98" x2="365" y2="106"/>
  </g>
  <g fill="currentColor" font-family="sans-serif" font-size="11" text-anchor="middle">
    <text x="255" y="24">X(e^(jω))</text>
    <text x="216" y="42">1</text>
    <text x="85" y="120">-π</text>
    <text x="150" y="120">-π/M</text>
    <text x="225" y="120">0</text>
    <text x="300" y="120">π/M</text>
    <text x="365" y="120">π</text>
    <text x="427" y="120">ω</text>
  </g>
</svg>

> **Question #1: Câu a (Công thức $X_1(Z)$ và $X_1(e^{j\omega})$ khi giảm tốc lấy mẫu $M$ lần)**
>
> Viết biểu thức $X_1(Z)$ theo $X(Z)$ và $X_1(e^{j\omega})$ theo $X(e^{j\omega})$ cho $x_1(n) = x(nM)$.

> **Answer #1: Câu a (Công thức $X_1(Z)$ và $X_1(e^{j\omega})$ khi giảm tốc lấy mẫu $M$ lần)**
>
> Định nghĩa dãy phụ chỉ giữ lại các mẫu tại bội của $M$:
>
> $$v(n) = x(n)\cdot\frac{1}{M}\sum_{k=0}^{M-1} e^{j\frac{2\pi k}{M}n}$$
>
> (Vì $\frac{1}{M}\sum_{k=0}^{M-1} e^{j\frac{2\pi k}{M}n} = 1$ khi $M \mid n$, và bằng $0$ khi $M \nmid n$.)
>
> Khi đó $X_1(Z) = \sum_{m=-\infty}^{\infty} x(mM)\,Z^{-m} = \sum_{n=-\infty}^{\infty} v(n)\,Z^{-n/M}$:
>
> $$X_1(Z) = \frac{1}{M}\sum_{k=0}^{M-1} \sum_{n=-\infty}^{\infty} x(n)\left(Z^{1/M} e^{-j\frac{2\pi k}{M}}\right)^{-n} = \frac{1}{M}\sum_{k=0}^{M-1} X\left(Z^{1/M} e^{-j\frac{2\pi k}{M}}\right)$$
>
> Thay $Z = e^{j\omega}$ thu được phổ của tín hiệu giảm tốc lấy mẫu (decimation):
>
> $$X_1(e^{j\omega}) = \frac{1}{M}\sum_{k=0}^{M-1} X\left(e^{j\frac{\omega - 2\pi k}{M}}\right)$$

> **Question #2: Câu b1 (Vẽ phổ $X_1(e^{j\omega})$ khi $\omega_c = \frac{\pi}{M}$)**
>
> Vẽ dạng phổ $X_1(e^{j\omega})$ và nêu thay đổi về bề rộng tần số, biên độ so với $X(e^{j\omega})$.

> **Answer #2: Câu b1 (Vẽ phổ $X_1(e^{j\omega})$ khi $\omega_c = \frac{\pi}{M}$)**
>
> Vì tín hiệu gốc $X(e^{j\omega})$ có băng thông $\omega_c = \dfrac{\pi}{M}$, khi giảm tốc $M$ lần:
>
> - Trục tần số bị **giãn ra $M$ lần** (đoạn $[-\pi/M, \pi/M]$ trải vừa khít $[-\pi, \pi]$ nên **không bị chồng phổ**).
> - Biên độ bị **giảm xuống $M$ lần** (nhân hệ số $\frac{1}{M}$).
> - Lặp lại tuần hoàn với chu kỳ $2\pi$.
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 460 125" width="460" height="125">
>   <g stroke="currentColor" fill="none" stroke-width="1.4">
>     <line x1="20" y1="92" x2="440" y2="92"/>
>     <polygon points="440,92 432,88 432,96" fill="currentColor" stroke="none"/>
>     <line x1="225" y1="108" x2="225" y2="14"/>
>     <polygon points="225,14 221,22 229,22" fill="currentColor" stroke="none"/>
>     <polyline points="20,76 55,58 95,48 135,58 175,92 215,58 225,48" stroke-width="1.4" stroke-dasharray="4,3"/>
>     <polyline points="115,92 162,58 225,46 288,58 335,92" stroke-width="1.8"/>
>     <polyline points="335,92 382,58 432,48" stroke-width="1.4" stroke-dasharray="4,3"/>
>     <line x1="115" y1="88" x2="115" y2="96"/>
>     <line x1="335" y1="88" x2="335" y2="96"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="11" text-anchor="middle">
>     <text x="257" y="25">X₁(e^(jω))</text>
>     <text x="210" y="43">1/M</text>
>     <text x="115" y="110">-π</text>
>     <text x="225" y="110">0</text>
>     <text x="335" y="110">π</text>
>     <text x="432" y="110">ω</text>
>   </g>
> </svg>

> **Question #3: Câu b2 (Vẽ phổ $X_2(e^{j\omega})$ của $x_2(n) = x_1(n/L)$)**
>
> Viết quan hệ giữa $X_2(e^{j\omega})$ và $X_1(e^{j\omega})$, sau đó vẽ dạng phổ minh họa (ví dụ $L = 2$).

> **Answer #3: Câu b2 (Vẽ phổ $X_2(e^{j\omega})$ của $x_2(n) = x_1(n/L)$)**
>
> Theo định nghĩa nội suy chèn $L - 1$ mẫu $0$:
>
> $$x_2(n) = \begin{cases} x_1\left(\dfrac{n}{L}\right) & n = kL,\; k \in \mathbb{Z} \\ 0 & n \text{ còn lại} \end{cases}$$
>
> Biến đổi Fourier:
>
> $$X_2(e^{j\omega}) = X_1\left(e^{j\omega L}\right)$$
>
> Phổ bị **nén tần số $L$ lần** (biên độ giữ nguyên $\frac{1}{M}$), do đó trong một chu kỳ $[-\pi, \pi]$ xuất hiện tổng cộng $L$ bản sao phổ (lặp lại với chu kỳ $\dfrac{2\pi}{L}$). Minh họa trường hợp $L = 2$:
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 460 125" width="460" height="125">
>   <g stroke="currentColor" fill="none" stroke-width="1.4">
>     <line x1="20" y1="92" x2="440" y2="92"/>
>     <polygon points="440,92 432,88 432,96" fill="currentColor" stroke="none"/>
>     <line x1="225" y1="108" x2="225" y2="14"/>
>     <polygon points="225,14 221,22 229,22" fill="currentColor" stroke="none"/>
>     <polyline points="22,60 65,46 105,58 145,92" stroke-width="1.8"/>
>     <polyline points="145,92 185,58 225,46 265,58 305,92" stroke-width="1.8"/>
>     <polyline points="305,92 345,58 385,46 428,60" stroke-width="1.8"/>
>     <line x1="65" y1="88" x2="65" y2="96"/>
>     <line x1="145" y1="88" x2="145" y2="96"/>
>     <line x1="305" y1="88" x2="305" y2="96"/>
>     <line x1="385" y1="88" x2="385" y2="96"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="11" text-anchor="middle">
>     <text x="260" y="25">X₂(e^(jω))</text>
>     <text x="210" y="42">1/M</text>
>     <text x="65" y="110">-π</text>
>     <text x="145" y="110">-π/2</text>
>     <text x="225" y="110">0</text>
>     <text x="305" y="110">π/2</text>
>     <text x="385" y="110">π</text>
>     <text x="432" y="110">ω</text>
>   </g>
> </svg>
>
> *(Tổng quát với $L$ bất kỳ: các bản sao đặt tâm tại $\omega = \dfrac{2k\pi}{L}$ và tiếp xúc nhau tại $\dfrac{(2k+1)\pi}{L}$.)*

#### Đề bài

**Bài tập 3.19.** Cho tín hiệu tương tự có phổ $X_a(\omega_a)$ dạng chữ V như Hình BT 3.19 dưới đây ($X_a(\omega_a) = |\omega_a|/\Omega_a$ với $|\omega_a| \le \Omega_a$, bằng $0$ ở ngoài):

<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 420 130" width="420" height="130">
  <g stroke="currentColor" fill="none" stroke-width="1.4">
    <line x1="25" y1="98" x2="395" y2="98"/>
    <polygon points="395,98 387,94 387,102" fill="currentColor" stroke="none"/>
    <line x1="205" y1="112" x2="205" y2="14"/>
    <polygon points="205,14 201,22 209,22" fill="currentColor" stroke="none"/>
    <polyline points="115,98 115,38 205,98 295,38 295,98" stroke-width="1.8"/>
    <line x1="200" y1="38" x2="210" y2="38" stroke-width="1.2"/>
  </g>
  <g fill="currentColor" font-family="sans-serif" font-size="11" text-anchor="middle">
    <text x="235" y="24">Xₐ(ωₐ)</text>
    <text x="192" y="42">1</text>
    <text x="115" y="116">-Ωₐ</text>
    <text x="205" y="116">0</text>
    <text x="295" y="116">Ωₐ</text>
    <text x="387" y="116">ωₐ</text>
  </g>
</svg>

Hãy vẽ phổ của tín hiệu lấy mẫu $X(e^{j\omega})$ theo trục tần số chuẩn hóa $\omega = \omega_a T_s$ trong 3 trường hợp:

- a) $F_s = F_{sNy}$
- b) $F_s = \dfrac{F_{sNy}}{2}$
- c) $F_s = 3\,F_{sNy}$

> **Question #1: Câu a (Phổ lấy mẫu khi $F_s = F_{sNy}$)**
>
> Vẽ và nhận xét phổ $X(e^{j\omega})$ khi lấy mẫu đúng bằng tần số Nyquist $F_s = F_{sNy} = 2F_a$.

> **Answer #1: Câu a (Phổ lấy mẫu khi $F_s = F_{sNy}$)**
>
> Khi $F_s = F_{sNy} = 2F_a$, tần số cắt $\Omega_a = 2\pi F_a$ được chuẩn hóa thành $\omega_{\max} = \dfrac{\Omega_a}{F_s} = \pi$.
>
> Phổ chữ V trải vừa khít chu kỳ chính $[-\pi, \pi]$, các bản sao lặp chu kỳ $2\pi$ tiếp xúc nhau tại $\pm\pi$, **không xảy ra chồng phổ** (khôi phục hoàn toàn tín hiệu gốc bằng LPF lý tưởng có $\omega_c = \pi$).
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 460 120" width="460" height="120">
>   <g stroke="currentColor" fill="none" stroke-width="1.4">
>     <line x1="20" y1="88" x2="440" y2="88"/>
>     <polygon points="440,88 432,84 432,92" fill="currentColor" stroke="none"/>
>     <line x1="225" y1="104" x2="225" y2="12"/>
>     <polygon points="225,12 221,20 229,20" fill="currentColor" stroke="none"/>
>     <polyline points="20,40 85,88 155,34 155,88" stroke-width="1.4" stroke-dasharray="4,3"/>
>     <polyline points="155,88 155,34 225,88 295,34 295,88" stroke-width="1.8"/>
>     <polyline points="295,88 295,34 365,88 430,40" stroke-width="1.4" stroke-dasharray="4,3"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="11" text-anchor="middle">
>     <text x="257" y="23">X(e^(jω))</text>
>     <text x="85" y="106">-2π</text>
>     <text x="155" y="106">-π</text>
>     <text x="225" y="106">0</text>
>     <text x="295" y="106">π</text>
>     <text x="365" y="106">2π</text>
>     <text x="432" y="106">ω</text>
>   </g>
> </svg>

> **Question #2: Câu b (Phổ lấy mẫu khi $F_s = \frac{F_{sNy}}{2}$)**
>
> Vẽ và nhận xét hiện tượng chồng phổ khi $F_s = \frac{F_{sNy}}{2} = F_a$.

> **Answer #2: Câu b (Phổ lấy mẫu khi $F_s = \frac{F_{sNy}}{2}$)**
>
> Khi $F_s = F_{sNy}/2 = F_a$, tần số cắt $\Omega_a$ được chuẩn hóa thành $\omega_{\max} = \dfrac{\Omega_a}{F_s} = 2\pi$.
>
> Mỗi bản sao chữ V trải rộng trên $[-2\pi, 2\pi]$ và chồng lấn lên các bản sao lân cận (dịch $\pm 2\pi k$). Trên mọi khoảng $(0, 2\pi)$:
>
> $$\frac{\omega}{2\pi} + \left(1 - \frac{\omega}{2\pi}\right) = 1$$
>
> Hai dốc ngược chiều cộng lại tạo thành **phổ phẳng hằng số** — xảy ra **chồng phổ nặng** (aliasing), không thể khôi phục tín hiệu gốc! *(Nét đứt là các bản sao thành phần; nét liền là phổ tổng.)*
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 460 120" width="460" height="120">
>   <g stroke="currentColor" fill="none" stroke-width="1.4">
>     <line x1="20" y1="88" x2="440" y2="88"/>
>     <polygon points="440,88 432,84 432,92" fill="currentColor" stroke="none"/>
>     <line x1="225" y1="104" x2="225" y2="12"/>
>     <polygon points="225,12 221,20 229,20" fill="currentColor" stroke="none"/>
>     <polyline points="85,38 225,88 365,38" stroke-width="1.2" stroke-dasharray="4,3"/>
>     <polyline points="20,70 85,88 225,38" stroke-width="1.2" stroke-dasharray="4,3"/>
>     <polyline points="225,38 365,88 430,70" stroke-width="1.2" stroke-dasharray="4,3"/>
>     <line x1="25" y1="38" x2="425" y2="38" stroke-width="2"/>
>     <line x1="85" y1="84" x2="85" y2="92"/>
>     <line x1="155" y1="84" x2="155" y2="92"/>
>     <line x1="295" y1="84" x2="295" y2="92"/>
>     <line x1="365" y1="84" x2="365" y2="92"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="11" text-anchor="middle">
>     <text x="257" y="23">X(e^(jω))</text>
>     <text x="210" y="33">1</text>
>     <text x="85" y="106">-2π</text>
>     <text x="155" y="106">-π</text>
>     <text x="225" y="106">0</text>
>     <text x="295" y="106">π</text>
>     <text x="365" y="106">2π</text>
>     <text x="432" y="106">ω</text>
>   </g>
> </svg>

> **Question #3: Câu c (Phổ lấy mẫu khi $F_s = 3F_{sNy}$)**
>
> Vẽ và nhận xét phổ $X(e^{j\omega})$ khi lấy mẫu dư $F_s = 3F_{sNy} = 6F_a$.

> **Answer #3: Câu c (Phổ lấy mẫu khi $F_s = 3F_{sNy}$)**
>
> Khi $F_s = 3F_{sNy}$, tần số cắt được nén xuống $\omega_{\max} = \dfrac{\Omega_a}{F_s} = \dfrac{\pi}{3}$.
>
> Các bản sao phổ co gọn vào $[-\pi/3, \pi/3]$, lặp lại tại $\pm 2\pi, \pm 4\pi, \dots$, để lại dải trống bảo vệ rộng trên $(\pi/3, \pi)$ — **không chồng phổ** và rất dễ dùng bộ lọc thông thấp thực tế để khôi phục tín hiệu gốc.
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 460 120" width="460" height="120">
>   <g stroke="currentColor" fill="none" stroke-width="1.4">
>     <line x1="20" y1="88" x2="440" y2="88"/>
>     <polygon points="440,88 432,84 432,92" fill="currentColor" stroke="none"/>
>     <line x1="225" y1="104" x2="225" y2="12"/>
>     <polygon points="225,12 221,20 229,20" fill="currentColor" stroke="none"/>
>     <polyline points="55,88 55,34 85,88 115,34 115,88" stroke-width="1.4" stroke-dasharray="4,3"/>
>     <polyline points="195,88 195,34 225,88 255,34 255,88" stroke-width="1.8"/>
>     <polyline points="335,88 335,34 365,88 395,34 395,88" stroke-width="1.4" stroke-dasharray="4,3"/>
>     <line x1="155" y1="84" x2="155" y2="92"/>
>     <line x1="295" y1="84" x2="295" y2="92"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="11" text-anchor="middle">
>     <text x="257" y="23">X(e^(jω))</text>
>     <text x="85" y="106">-2π</text>
>     <text x="155" y="106">-π</text>
>     <text x="195" y="106">-π/3</text>
>     <text x="225" y="106">0</text>
>     <text x="255" y="106">π/3</text>
>     <text x="295" y="106">π</text>
>     <text x="365" y="106">2π</text>
>     <text x="432" y="106">ω</text>
>   </g>
> </svg>

#### Đề bài

**Bài tập 3.20.** Cho tín hiệu $x(n)$ lấy mẫu chu kỳ $T_s$. Tạo tín hiệu mới $x_1(n)$ với chu kỳ $\dfrac{T_s}{2}$ bằng phép nội suy tuyến tính:

$$x_1(n) = \begin{cases} x\left(\dfrac{n}{2}\right) & n \text{ chẵn} \\ \dfrac{1}{2}\left[x\left(\dfrac{n - 1}{2}\right) + x\left(\dfrac{n + 1}{2}\right)\right] & n \text{ lẻ} \end{cases}$$

Hãy tìm phổ $X_1(e^{j\omega})$ nếu phổ của $x(n)$ là:

$$X(e^{j\omega}) = \begin{cases} 1 & 0 \le |\omega| \le \omega_c \\ 0 & \omega \text{ còn lại} \end{cases}$$

> **Question #1: Tìm phổ $X_1(e^{j\omega})$ sau nội suy tuyến tính hệ số 2**
>
> Biểu diễn $x_1(n)$ qua khâu chèn $0$ hệ số $2$ nối tiếp bộ lọc nội suy tuyến tính $h_{\text{int}}(n)$, từ đó tìm biểu thức $X_1(e^{j\omega})$ trên $[-\pi, \pi]$ và minh họa bằng đồ thị.

> **Answer #1: Tìm phổ $X_1(e^{j\omega})$ sau nội suy tuyến tính hệ số 2**
>
> Định nghĩa tín hiệu nâng tần (chèn $0$ hệ số $2$):
>
> $$v(n) = \begin{cases} x\left(\dfrac{n}{2}\right) & n \text{ chẵn} \\ 0 & n \text{ lẻ} \end{cases} \implies V(e^{j\omega}) = X(e^{j2\omega})$$
>
> Khi đó $x_1(n) = v(n) * h_{\text{int}}(n)$ với bộ lọc nội suy tuyến tính bậc $2$:
>
> $$h_{\text{int}}(n) = \frac{1}{2}\delta(n + 1) + \delta(n) + \frac{1}{2}\delta(n - 1) \implies H_{\text{int}}(e^{j\omega}) = 1 + \cos\omega = 2\cos^2\left(\frac{\omega}{2}\right)$$
>
> Suy ra phổ đầu ra:
>
> $$X_1(e^{j\omega}) = (1 + \cos\omega)\,X(e^{j2\omega})$$
>
> Do $X(e^{j2\omega}) = 1$ trên $[-\pi, \pi]$ khi $|2\omega| \le \omega_c$ hoặc $|2\omega - 2\pi| \le \omega_c$ (hay $|2\omega + 2\pi| \le \omega_c$):
>
> $$X_1(e^{j\omega}) = \begin{cases} 1 + \cos\omega & |\omega| \le \dfrac{\omega_c}{2} \;\text{ hoặc }\; \pi - \dfrac{\omega_c}{2} \le |\omega| \le \pi \\ 0 & \dfrac{\omega_c}{2} < |\omega| < \pi - \dfrac{\omega_c}{2} \end{cases}$$
>
> Minh họa với $\omega_c = \dfrac{\pi}{2}$ (dải thông tại $|\omega| \le \frac{\pi}{4}$ biên độ từ $2$ xuống $\approx 1{,}71$, và ảnh phổ dư tại $\frac{3\pi}{4} \le |\omega| \le \pi$ bị bộ lọc $1 + \cos\omega$ suy giảm xuống $\le 0{,}29$ và bằng $0$ tại $\pm\pi$):
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 460 125" width="460" height="125">
>   <g stroke="currentColor" fill="none" stroke-width="1.4">
>     <line x1="20" y1="95" x2="440" y2="95"/>
>     <polygon points="440,95 432,91 432,99" fill="currentColor" stroke="none"/>
>     <line x1="225" y1="110" x2="225" y2="12"/>
>     <polygon points="225,12 221,20 229,20" fill="currentColor" stroke="none"/>
>     <path d="M 85,95 Q 115,89 120,85 L 120,95" stroke-width="1.8"/>
>     <path d="M 190,95 L 190,35 Q 225,22 260,35 L 260,95" stroke-width="1.8"/>
>     <path d="M 330,95 L 330,85 Q 335,89 365,95" stroke-width="1.8"/>
>     <path d="M 85,95 Q 155,88 225,25 Q 295,88 365,95" stroke-width="1" stroke-dasharray="3,3"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="10.5" text-anchor="middle">
>     <text x="262" y="23">X₁(e^(jω))</text>
>     <text x="215" y="27">2</text>
>     <text x="85" y="112">-π</text>
>     <text x="122" y="112">-3π/4</text>
>     <text x="188" y="112">-π/4</text>
>     <text x="225" y="112">0</text>
>     <text x="262" y="112">π/4</text>
>     <text x="328" y="112">3π/4</text>
>     <text x="365" y="112">π</text>
>     <text x="432" y="112">ω</text>
>   </g>
> </svg>
