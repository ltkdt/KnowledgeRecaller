# Trường điện từ

## Chương 10: Truyền sóng điện từ (Electromagnetic Wave Propagation) — Bài tập có lời giải


### Bài 10.1: Đặc trưng sóng điều hòa trong không gian tự do (Ví dụ 10.1)

#### Đề bài

Trong không gian tự do, điện trường cho bởi $\mathbf{E} = 50\cos(10^8 t + \beta x)\,\mathbf{a}_y$ V/m. Hãy xác định (a) hướng truyền sóng, (b) hằng số pha $\beta$ và thời gian cần để sóng truyền được quãng đường $\lambda/2$, (c) phác thảo dạng sóng tại $t = 0$, $T/4$ và $T/2$. (Ví dụ 10.1, trang 415)

> **Question #1: Hướng truyền sóng và hằng số pha $\beta$**
>
> Từ pha $(10^8 t + \beta x)$ suy ra chiều truyền sóng và tính $\beta$ trong không gian tự do.

> **Answer #1: Hướng truyền sóng và hằng số pha $\beta$**
>
> - Hai số hạng thời gian $10^8 t$ và không gian $\beta x$ **cùng dấu**, nên sóng truyền theo chiều **$-\mathbf{a}_x$**.
> - Trong không gian tự do $u = c = 3\times 10^8$ m/s, $\omega = 10^8$ rad/s:
>
> $$\beta = \frac{\omega}{c} = \frac{10^8}{3\times 10^8} = \frac{1}{3} = 0.3333\ \text{rad/m}$$

> **Question #2: Thời gian sóng đi được quãng đường $\lambda/2$**
>
> Tính chu kỳ $T$ (hoặc bước sóng $\lambda$) rồi suy ra thời gian $t_1$ để sóng truyền quãng đường $\lambda/2$.

> **Answer #2: Thời gian sóng đi được quãng đường $\lambda/2$**
>
> Bước sóng $\lambda = \dfrac{2\pi}{\beta} = 6\pi = 18.85$ m, và chu kỳ $T = \dfrac{2\pi}{\omega} = 62.83$ ns. Sóng đi được một bước sóng trong 1 chu kỳ $T$, nên đi được $\lambda/2$ mất:
>
> $$t_1 = \frac{T}{2} = \frac{\pi}{\omega} = \frac{\pi}{10^8} = 31.42\ \text{ns}$$

> **Question #3: Biểu thức sóng tại $t = 0$, $T/4$, $T/2$**
>
> Thay $t = 0$, $T/4 = \pi/(2\omega)$ và $T/2 = \pi/\omega$ vào $E_y(x,t)$ để mô tả sự dịch chuyển sóng.

> **Answer #3: Biểu thức sóng tại $t = 0$, $T/4$, $T/2$**
>
> - $t = 0$: $E_y = 50\cos(\beta x)$ V/m (cực đại tại $x = 0$).
> - $t = T/4$: $E_y = 50\cos(\beta x + \pi/2) = -50\sin(\beta x)$ V/m (cực đại dịch sang $x = -\lambda/4$).
> - $t = T/2$: $E_y = 50\cos(\beta x + \pi) = -50\cos(\beta x)$ V/m (cực đại dịch sang $x = -\lambda/2$).
>
> Qua mỗi $T/4$, toàn bộ dạng sóng dịch sang trái (theo $-\mathbf{a}_x$) đúng $\lambda/4$.


### Bài 10.2: Sóng từ trường trong không gian tự do (Bài tập 10.1)

#### Đề bài

Trong không gian tự do, từ trường cho bởi $\mathbf{H} = 0.1\cos(2\times 10^8 t - kx)\,\mathbf{a}_y$ A/m. Hãy tính (a) $k$, $\lambda$, và $T$, (b) thời gian $t_1$ để sóng truyền được quãng đường $\lambda/8$, (c) biểu thức sóng tại $t = t_1$. (Bài tập 10.1, trang 417)

> **Question #1: Tính $k$, $\lambda$ và $T$**
>
> Xác định số sóng $k$, bước sóng $\lambda$ và chu kỳ $T$ với $\omega = 2\times 10^8$ rad/s trong không gian tự do.

> **Answer #1: Tính $k$, $\lambda$ và $T$**
>
> $$k = \frac{\omega}{c} = \frac{2\times 10^8}{3\times 10^8} = \frac{2}{3} \approx 0.667\ \text{rad/m}$$
>
> $$\lambda = \frac{2\pi}{k} = 3\pi = 9.425\ \text{m}, \qquad T = \frac{2\pi}{\omega} = \pi\times 10^{-8} = 31.42\ \text{ns}$$
>
> Khớp đáp số sách: $0.667$ rad/m, $9.425$ m, $31.42$ ns.

> **Question #2: Thời gian $t_1$ đi được $\lambda/8$ và dạng sóng tại $t_1$**
>
> Tính $t_1 = T/8$ và thay vào $H_y(x,t)$.

> **Answer #2: Thời gian $t_1$ đi được $\lambda/8$ và dạng sóng tại $t_1$**
>
> $$t_1 = \frac{T}{8} = \frac{31.42}{8} = 3.927\ \text{ns}$$
>
> Khi đó $\omega t_1 = \dfrac{\pi}{4}$, nên sóng truyền sang phải ($+\mathbf{a}_x$) đúng $\lambda/8$:
>
> $$H_y(x, t_1) = 0.1\cos\left(\frac{\pi}{4} - kx\right) = 0.1\cos\left(kx - \frac{\pi}{4}\right)\ \text{A/m}$$
>
> Khớp đáp số sách $3.927$ ns.


### Bài 10.3: Sóng trong điện môi có tổn hao (Ví dụ 10.2)

#### Đề bài

Trong một môi trường điện môi có tổn hao với $\eta = 200\angle 30^\circ\ \Omega$, từ trường được cho bởi $\mathbf{H} = 10 e^{-\alpha x}\cos(\omega t - 0.5x)\,\mathbf{a}_y$ A/m. Hãy tìm $\mathbf{E}$, $\alpha$, độ sâu xuyên thấu $\delta$ và kiểu phân cực của sóng. (Ví dụ 10.2, trang 428)

> **Question #1: Xác định phương và biểu thức tức thời của $\mathbf{E}$**
>
> Dùng $\mathbf{a}_k \times \mathbf{a}_H = -\mathbf{a}_E$ và pha trở kháng $\theta_\eta = 30^\circ$ ($\mathbf{E}$ sớm pha hơn $\mathbf{H}$).

> **Answer #1: Xác định phương và biểu thức tức thời của $\mathbf{E}$**
>
> Sóng truyền theo $\mathbf{a}_k = \mathbf{a}_x$ và $\mathbf{a}_H = \mathbf{a}_y$, nên:
>
> $$-\mathbf{a}_E = \mathbf{a}_k \times \mathbf{a}_H = \mathbf{a}_x \times \mathbf{a}_y = \mathbf{a}_z \implies \mathbf{a}_E = -\mathbf{a}_z$$
>
> Biên độ điện trường: $E_0 = |\eta| H_0 = 200 \times 10 = 2000$ V/m $= 2$ kV/m. Vì $\mathbf{E}$ sớm pha hơn $\mathbf{H}$ một góc $\theta_\eta = 30^\circ = \pi/6$:
>
> $$\mathbf{E}(x, t) = -2 e^{-\alpha x}\cos\left(\omega t - 0.5x + \frac{\pi}{6}\right)\mathbf{a}_z\ \text{kV/m}$$

> **Question #2: Tính $\alpha$, độ sâu xuyên thấu $\delta$ và kiểu phân cực**
>
> Từ $\theta_\eta = 30^\circ$ và $\beta = 0.5$ rad/m, suy ra $\alpha$, $\delta$ và phân cực sóng.

> **Answer #2: Tính $\alpha$, độ sâu xuyên thấu $\delta$ và kiểu phân cực**
>
> Ta có $\tan 2\theta_\eta = \dfrac{\sigma}{\omega\varepsilon} = \tan 60^\circ = \sqrt{3}$, hoặc dùng trực tiếp $\dfrac{\alpha}{\beta} = \tan\theta_\eta = \tan 30^\circ = \dfrac{1}{\sqrt{3}}$:
>
> $$\alpha = \frac{\beta}{\sqrt{3}} = \frac{0.5}{\sqrt{3}} = 0.2887\ \text{Np/m}$$
>
> $$\delta = \frac{1}{\alpha} = 2\sqrt{3} = 3.464\ \text{m}$$
>
> Sóng phân cực tuyến tính theo phương $z$ (hoặc $-z$).


### Bài 10.4: Tìm các tham số môi trường tổn hao từ điện trường (Bài tập 10.2)

#### Đề bài

Một sóng phẳng truyền trong môi trường có $\varepsilon_r = 8$, $\mu_r = 2$ với điện trường $\mathbf{E} = 0.5 e^{-z/3}\sin(10^8 t - \beta z)\,\mathbf{a}_x$ V/m. Hãy tìm (a) $\beta$, (b) tang góc tổn hao $\tan\theta$, (c) trở kháng sóng nội $\eta$, (d) vận tốc sóng $u$, (e) biểu thức từ trường $\mathbf{H}$. (Bài tập 10.2, trang 430)

> **Question #1: Tính $\tan\theta$ và hằng số pha $\beta$**
>
> Từ $\alpha = 1/3$ Np/m, $\omega = 10^8$ rad/s, $\varepsilon_r = 8$, $\mu_r = 2$, giải phương trình $\alpha$ để tìm $\tan\theta = \sigma/(\omega\varepsilon)$ rồi suy ra $\beta$.

> **Answer #1: Tính $\tan\theta$ và hằng số pha $\beta$**
>
> Đặt $\beta_0 = \omega\sqrt{\mu\varepsilon} = \dfrac{10^8\sqrt{2\times 8}}{3\times 10^8} = \dfrac{4}{3}$ rad/m. Từ công thức $\alpha$:
>
> $$\alpha^2 = \frac{\beta_0^2}{2}\left[\sqrt{1 + \tan^2\theta} - 1\right] \implies \sqrt{1 + \tan^2\theta} = 1 + \frac{2\alpha^2}{\beta_0^2} = 1 + \frac{2(1/9)}{16/9} = 1.125$$
>
> Suy ra:
>
> $$\tan\theta = \sqrt{1.125^2 - 1} = \sqrt{0.2656} = 0.5154$$
>
> $$\beta = \beta_0\sqrt{\frac{1.125 + 1}{2}} = \frac{4}{3}\sqrt{1.0625} = 1.374\ \text{rad/m}$$
>
> Khớp đáp số sách: $\beta = 1.374$ rad/m, $\tan\theta = 0.5154$.

> **Question #2: Trở kháng sóng $\eta$, vận tốc sóng $u$ và từ trường $\mathbf{H}$**
>
> Tính $|\eta|, \theta_\eta$, $u = \omega/\beta$ và suy ra $\mathbf{H}(z,t)$ từ $\mathbf{a}_H = \mathbf{a}_z \times \mathbf{a}_x = \mathbf{a}_y$.

> **Answer #2: Trở kháng sóng $\eta$, vận tốc sóng $u$ và từ trường $\mathbf{H}$**
>
> $$|\eta| = \frac{\sqrt{\mu/\varepsilon}}{(1 + \tan^2\theta)^{1/4}} = \frac{120\pi\sqrt{2/8}}{(1.125)^{1/2}} = \frac{60\pi}{1.0607} = 177.72\ \Omega$$
>
> $$\theta_\eta = \frac{1}{2}\arctan(0.5154) = 13.63^\circ$$
>
> $$u = \frac{\omega}{\beta} = \frac{10^8}{1.3744} = 7.276\times 10^7\ \text{m/s}$$
>
> Biên độ từ trường $H_0 = \dfrac{E_0}{|\eta|} = \dfrac{0.5}{177.72} = 2.813$ mA/m, $\mathbf{H}$ trễ pha $\theta_\eta = 13.63^\circ$ so với $\mathbf{E}$:
>
> $$\mathbf{H}(z, t) = 2.813\,e^{-z/3}\sin(10^8 t - 1.374z - 13.63^\circ)\,\mathbf{a}_y\ \text{mA/m}$$
>
> (Sách in $u = 7.278\times 10^7$ m/s và $H_0 = 2.817$ mA/m do làm tròn trung gian.)


### Bài 10.5: Môi trường không tổn hao — tìm $\mathbf{E}$ từ $\mathbf{H}$ (Ví dụ 10.3)

#### Đề bài

Trong một môi trường không tổn hao ($\sigma = 0$) có $\eta = 60\pi\ \Omega$, $\mu_r = 1$, từ trường là $\mathbf{H} = -0.1\cos(\omega t - z)\,\mathbf{a}_x + 0.5\sin(\omega t - z)\,\mathbf{a}_y$ A/m. Hãy tính $\varepsilon_r$, $\omega$ và tìm $\mathbf{E}$. (Ví dụ 10.3, trang 430)

> **Question #1: Tính $\varepsilon_r$ và $\omega$**
>
> Dùng $\eta = \eta_0\sqrt{\mu_r/\varepsilon_r}$ và $\beta = \omega\sqrt{\mu\varepsilon}$ với $\beta = 1$ rad/m.

> **Answer #1: Tính $\varepsilon_r$ và $\omega$**
>
> $$\eta = \frac{120\pi}{\sqrt{\varepsilon_r}} = 60\pi \implies \sqrt{\varepsilon_r} = 2 \implies \varepsilon_r = 4$$
>
> Với $\beta = 1$ rad/m:
>
> $$\omega = \frac{\beta}{\sqrt{\mu\varepsilon}} = \frac{c\beta}{\sqrt{\varepsilon_r}} = \frac{3\times 10^8 \times 1}{2} = 1.5\times 10^8\ \text{rad/s}$$

> **Question #2: Xác định điện trường $\mathbf{E}$**
>
> Tách $\mathbf{H}$ thành hai thành phần trực giao theo $x$ và $y$, áp dụng $\mathbf{a}_E = -\mathbf{a}_k \times \mathbf{a}_H$ cho từng thành phần.

> **Answer #2: Xác định điện trường $\mathbf{E}$**
>
> Sóng truyền theo $\mathbf{a}_k = \mathbf{a}_z$ và $\mathbf{E}, \mathbf{H}$ đồng pha (môi trường không tổn hao):
>
> - Với $H_x = -0.1\cos(\omega t - z)\,\mathbf{a}_x$: $\mathbf{a}_{E1} = -(\mathbf{a}_z \times \mathbf{a}_x) = -\mathbf{a}_y$, biên độ $(0.1)(60\pi) = 6\pi = 18.85$ V/m, dấu trừ nhân trừ thành cộng: $+18.85\cos(\omega t - z)\,\mathbf{a}_y$.
> - Với $H_y = 0.5\sin(\omega t - z)\,\mathbf{a}_y$: $\mathbf{a}_{E2} = -(\mathbf{a}_z \times \mathbf{a}_y) = +\mathbf{a}_x$, biên độ $(0.5)(60\pi) = 30\pi = 94.25$ V/m: $+94.25\sin(\omega t - z)\,\mathbf{a}_x$.
>
> Kết quả:
>
> $$\mathbf{E}(z, t) = 94.25\sin(1.5\times 10^8 t - z)\,\mathbf{a}_x + 18.85\cos(1.5\times 10^8 t - z)\,\mathbf{a}_y\ \text{V/m}$$


### Bài 10.6: Sóng trong môi trường không từ tính (Bài tập 10.3)

#### Đề bài

Trong một môi trường không từ tính ($\mu = \mu_0$, không tổn hao), điện trường cho bởi $\mathbf{E} = 50\sin(10^8 t + 2z)\,\mathbf{a}_y$ V/m. Hãy xác định (a) hướng truyền sóng, (b) $\lambda$, $f$, và $\varepsilon_r$, (c) biểu thức từ trường $\mathbf{H}$. (Bài tập 10.3, trang 432)

> **Question #1: Hướng truyền, $\lambda$, $f$ và $\varepsilon_r$**
>
> Đọc $\omega = 10^8$ rad/s, $\beta = 2$ rad/m và dấu pha $(10^8 t + 2z)$ để tính các đại lượng.

> **Answer #1: Hướng truyền, $\lambda$, $f$ và $\varepsilon_r$**
>
> - (a) Dấu $+$ giữa $10^8 t$ và $2z$ $\Rightarrow$ sóng truyền theo chiều **$-\mathbf{a}_z$** ($\mathbf{a}_k = -\mathbf{a}_z$).
> - (b):
>
> $$\lambda = \frac{2\pi}{\beta} = \pi = 3.142\ \text{m}, \qquad f = \frac{\omega}{2\pi} = \frac{10^8}{2\pi} = 15.92\ \text{MHz}$$
>
> $$\beta = \frac{\omega\sqrt{\varepsilon_r}}{c} \implies \sqrt{\varepsilon_r} = \frac{2\times 3\times 10^8}{10^8} = 6 \implies \varepsilon_r = 36$$
>
> Khớp đáp số sách: $3.142$ m, $15.92$ MHz, $\varepsilon_r = 36$.

> **Question #2: Xác định từ trường $\mathbf{H}$**
>
> Tính $\eta = \eta_0/\sqrt{\varepsilon_r}$ và $\mathbf{a}_H = \mathbf{a}_k \times \mathbf{a}_E$.

> **Answer #2: Xác định từ trường $\mathbf{H}$**
>
> $$\eta = \frac{120\pi}{6} = 20\pi = 62.83\ \Omega, \qquad H_0 = \frac{50}{20\pi} = 0.7958\ \text{A/m}$$
>
> Hướng: $\mathbf{a}_H = (-\mathbf{a}_z) \times \mathbf{a}_y = +\mathbf{a}_x$. Vậy:
>
> $$\mathbf{H}(z, t) = 0.7958\sin(10^8 t + 2z)\,\mathbf{a}_x\ \text{A/m}$$
>
> Khớp đáp số sách.


### Bài 10.7: Sóng phẳng trong chất dẫn điện tốt (Ví dụ 10.4)

#### Đề bài

Một sóng phẳng có điện trường $\mathbf{E} = 2 e^{-\alpha z}\sin(10^8 t - \beta z)\,\mathbf{a}_y$ V/m truyền trong môi trường với $\varepsilon_r = 1$, $\mu_r = 20$, $\sigma = 3$ S/m. Hãy tính $\alpha$, $\beta$ và xác định $\mathbf{H}$. (Ví dụ 10.4, trang 432)

> **Question #1: Kiểm tra loại môi trường và tính $\alpha, \beta$**
>
> Tính tỉ số $\sigma/(\omega\varepsilon)$ để quyết định dùng công thức chất dẫn tốt hay tổng quát.

> **Answer #1: Kiểm tra loại môi trường và tính $\alpha, \beta$**
>
> $$\frac{\sigma}{\omega\varepsilon} = \frac{3}{(10^8)(10^{-9}/36\pi)} = 3393 \gg 1$$
>
> Do đó môi trường là **chất dẫn điện tốt**, nên:
>
> $$\alpha = \beta = \sqrt{\frac{\omega\mu\sigma}{2}} = \sqrt{\frac{(10^8)(20\times 4\pi\times 10^{-7})(3)}{2}} = \sqrt{1200\pi} = 61.4\ \text{(Np/m, rad/m)}$$

> **Question #2: Trở kháng $\eta$ và biểu thức từ trường $\mathbf{H}$**
>
> Tính $|\eta|$, góc pha $\theta_\eta = 45^\circ$ và chiều $\mathbf{a}_H$.

> **Answer #2: Trở kháng $\eta$ và biểu thức từ trường $\mathbf{H}$**
>
> $$|\eta| = \sqrt{\frac{\omega\mu}{\sigma}} = \sqrt{\frac{10^8 \times 20\times 4\pi\times 10^{-7}}{3}} = \sqrt{\frac{800\pi}{3}} = 28.94\ \Omega, \qquad \theta_\eta = 45^\circ = \frac{\pi}{4}$$
>
> $$H_0 = \frac{E_0}{|\eta|} = \frac{2}{28.94} = 69.1\ \text{mA/m}, \qquad \mathbf{a}_H = \mathbf{a}_z \times \mathbf{a}_y = -\mathbf{a}_x$$
>
> Kết quả:
>
> $$\mathbf{H}(z, t) = -69.1\,e^{-61.4z}\sin\left(10^8 t - 61.4z - \frac{\pi}{4}\right)\mathbf{a}_x\ \text{mA/m}$$


### Bài 10.8: Truyền sóng trong điện môi tổn hao theo trục $y$ (Bài tập 10.4)

#### Đề bài

Một sóng phẳng đều truyền theo chiều $+y$ trong môi trường có $\varepsilon_r = 4$, $\mu_r = 1$, $\sigma = 10^{-2}$ S/m. Tại $y = 0$, điện trường là $\mathbf{E}(0, t) = 30\cos(10^9\pi t + \pi/4)\,\mathbf{a}_z$ V/m. Hãy tìm (a) $\mathbf{E}$ tại $y = 1$ m, $t = 2$ ns; (b) quãng đường sóng truyền để dịch pha $10^\circ$; (c) quãng đường để biên độ giảm $40\%$; (d) $\mathbf{H}$ tại $y = 2$ m, $t = 2$ ns. (Bài tập 10.4, trang 433)

> **Question #1: Tính $\alpha, \beta, |\eta|, \theta_\eta$ của môi trường**
>
> Kiểm tra $\sigma/(\omega\varepsilon)$ với $\omega = 10^9\pi$ rad/s ($f = 500$ MHz) và tính các tham số truyền sóng.

> **Answer #1: Tính $\alpha, \beta, |\eta|, \theta_\eta$ của môi trường**
>
> $$\tan\theta = \frac{\sigma}{\omega\varepsilon} = \frac{10^{-2}}{(10^9\pi)\left(4\times\frac{10^{-9}}{36\pi}\right)} = 0.09$$
>
> Môi trường là điện môi tổn hao vừa (dùng công thức tổng quát):
>
> $$\alpha = 0.9415\ \text{Np/m}, \qquad \beta = 20.965\ \text{rad/m}$$
>
> $$|\eta| = 188.12\ \Omega, \qquad \theta_\eta = \frac{1}{2}\arctan(0.09) = 2.57^\circ = 0.0449\ \text{rad}$$

> **Question #2: Tính $\mathbf{E}$ tại $y = 1$ m, $t = 2$ ns**
>
> Thay $y = 1$, $t = 2\times 10^{-9}$ vào $\mathbf{E}(y,t) = 30 e^{-\alpha y}\cos(\omega t - \beta y + \pi/4)\,\mathbf{a}_z$.

> **Answer #2: Tính $\mathbf{E}$ tại $y = 1$ m, $t = 2$ ns**
>
> Với $\omega t = (10^9\pi)(2\times 10^{-9}) = 2\pi$:
>
> $$E_z(1, 2\ \text{ns}) = 30\,e^{-0.9415}\cos\left(2\pi - 20.965 + \frac{\pi}{4}\right) = 11.70 \times 0.2383 = 2.789\ \text{V/m}$$
>
> Suy ra $\mathbf{E} = 2.789\,\mathbf{a}_z$ V/m (khớp đáp số sách $2.787\,\mathbf{a}_z$ V/m).

> **Question #3: Quãng đường dịch pha $10^\circ$ và quãng đường giảm $40\%$ biên độ**
>
> Dùng $\beta\,\Delta y = \Delta\phi$ (đổi sang radian) và $e^{-\alpha d} = 1 - 0.4 = 0.6$.

> **Answer #3: Quãng đường dịch pha $10^\circ$ và quãng đường giảm $40\%$ biên độ**
>
> - Dịch pha $10^\circ = \dfrac{10\pi}{180}$ rad:
>
> $$\Delta y = \frac{10\pi/180}{20.965} = 8.325\times 10^{-3}\ \text{m} = 8.325\ \text{mm}$$
>
> - Biên độ giảm $40\%$ (còn $60\%$):
>
> $$e^{-\alpha d} = 0.6 \implies d = \frac{-\ln 0.6}{0.9415} = 0.5426\ \text{m} = 542.6\ \text{mm}$$
>
> Khớp đáp số sách $8.325$ mm và $542$ mm.

> **Question #4: Tính $\mathbf{H}$ tại $y = 2$ m, $t = 2$ ns**
>
> Xác định $\mathbf{a}_H = \mathbf{a}_y \times \mathbf{a}_z = +\mathbf{a}_x$ và thay $y = 2$ m, $t = 2$ ns vào $\mathbf{H}(y,t)$.

> **Answer #4: Tính $\mathbf{H}$ tại $y = 2$ m, $t = 2$ ns**
>
> $$H_0 = \frac{30}{188.12} = 159.47\ \text{mA/m}, \qquad \mathbf{a}_H = \mathbf{a}_y \times \mathbf{a}_z = +\mathbf{a}_x$$
>
> $$\mathbf{H}(2, 2\ \text{ns}) = 159.47\,e^{-0.9415\times 2}\cos\left(2\pi - 2\times 20.965 + \frac{\pi}{4} - 0.0449\right)\mathbf{a}_x$$
>
> Pha góc tương đương $160.0^\circ$ ($\cos 160.0^\circ = -0.9397$), nên:
>
> $$\mathbf{H}(2, 2\ \text{ns}) = 159.47 \times 0.1522 \times (-0.9397)\,\mathbf{a}_x = -22.80\,\mathbf{a}_x\ \text{mA/m}$$
>
> *Lưu ý*: Đáp số sách in $-4.71\,\mathbf{a}_x$ mA/m không khớp với các dữ kiện đã cho; kết quả tự nhất quán là $-22.80\,\mathbf{a}_x$ mA/m.


### Bài 10.9: Phân bố mật độ dòng mặt trong chất dẫn điện tốt (Ví dụ 10.5 & Bài tập 10.5)

#### Đề bài

Sóng phẳng $\mathbf{E} = E_0\cos(\omega t - \beta z)\,\mathbf{a}_x$ chiếu vuông góc vào một chất dẫn điện tốt chiếm vùng $z \ge 0$ (Ví dụ 10.5, trang 433). Hãy tìm phân bố mật độ dòng $\mathbf{J}_s(z)$ trong chất dẫn, và tính độ lớn dòng tổng qua dải rộng $w$ theo trục $y$ và sâu vô hạn theo trục $z$ (Bài tập 10.5, trang 434).

> **Question #1: Phân bố mật độ dòng $\mathbf{J}_s(z)$ trong chất dẫn điện tốt**
>
> Dùng $\mathbf{J}_s = \sigma\mathbf{E}_s$ và $\alpha = \beta = 1/\delta$ cho chất dẫn tốt.

> **Answer #1: Phân bố mật độ dòng $\mathbf{J}_s(z)$ trong chất dẫn điện tốt**
>
> Trong chất dẫn điện tốt ($\gamma = \alpha + j\beta = \dfrac{1+j}{\delta}$):
>
> $$E_{xs}(z) = E_{xs}(0) e^{-\gamma z} = E_{xs}(0) e^{-z(1+j)/\delta}$$
>
> Suy ra:
>
> $$J_{xs}(z) = \sigma E_{xs}(z) = J_{xs}(0)\,e^{-z(1+j)/\delta}$$
>
> với $J_{xs}(0) = \sigma E_{xs}(0)$ là mật độ dòng tại bề mặt $z = 0$.

> **Question #2: Độ lớn dòng tổng qua dải rộng $w$, sâu vô hạn**
>
> Tính tích phân $I_s = \int_0^w \int_0^\infty J_{xs}(z)\,dz\,dy$ rồi lấy mô-đun $|I_s|$.

> **Answer #2: Độ lớn dòng tổng qua dải rộng $w$, sâu vô hạn**
>
> $$I_s = w \int_0^\infty J_{xs}(0)\,e^{-z(1+j)/\delta}\,dz = w\,J_{xs}(0)\left.\frac{e^{-z(1+j)/\delta}}{-(1+j)/\delta}\right|_0^\infty = \frac{w\,\delta\,J_{xs}(0)}{1+j}$$
>
> Lấy độ lớn (vì $|1+j| = \sqrt{2}$):
>
> $$|I_s| = \frac{J_{xs}(0)\,w\,\delta}{\sqrt{2}}$$
>
> Khớp đáp số sách. Dòng tổng này có pha trễ $45^\circ$ so với dòng trên bề mặt $z = 0$.


### Bài 10.10: Điện trở DC và AC của cáp đồng trục (Ví dụ 10.6)

#### Đề bài

Một cáp đồng trục bằng đồng ($\sigma = 5.8\times 10^7$ S/m, $\mu = \mu_0$) dài $\ell = 2$ m có bán kính lõi trong $a = 2$ mm, bán kính trong vỏ ngoài $b = 6$ mm và bề dày vỏ ngoài $t = 1$ mm. Tính điện trở của cáp tại (a) DC và (b) $f = 100$ MHz. (Ví dụ 10.6, trang 434)

> **Question #1: Điện trở một chiều $R_{dc}$ của cáp đồng trục**
>
> Tính tổng điện trở nối tiếp $R_{dc} = R_i + R_o$ của lõi trong và vỏ ngoài bằng công thức $R = \ell/(\sigma S)$.

> **Answer #1: Điện trở một chiều $R_{dc}$ của cáp đồng trục**
>
> - Lõi trong ($S_i = \pi a^2$):
>
> $$R_i = \frac{\ell}{\sigma \pi a^2} = \frac{2}{(5.8\times 10^7)\pi(2\times 10^{-3})^2} = 2.744\ \text{m}\Omega$$
>
> - Vỏ ngoài ($S_o = \pi[(b+t)^2 - b^2] = \pi(7^2 - 6^2)\times 10^{-6}$):
>
> $$R_o = \frac{2}{(5.8\times 10^7)\pi(13\times 10^{-6})} = 0.8443\ \text{m}\Omega$$
>
> Tổng: $R_{dc} = 2.744 + 0.8443 = 3.588\ \text{m}\Omega$ (sách làm tròn $3.587\ \text{m}\Omega$).

> **Question #2: Điện trở xoay chiều $R_{ac}$ tại $f = 100$ MHz**
>
> Tính độ sâu xuyên thấu $\delta$, so sánh với $a, t$, rồi dùng $R_s = 1/(\sigma\delta)$ và $R_{ac} = R_s \ell / w$.

> **Answer #2: Điện trở xoay chiều $R_{ac}$ tại $f = 100$ MHz**
>
> $$\delta = \frac{1}{\sqrt{\pi f \mu_0 \sigma}} = \frac{1}{\sqrt{\pi(10^8)(4\pi\times 10^{-7})(5.8\times 10^7)}} = 6.609\ \mu\text{m}$$
>
> Vì $\delta \ll a$ và $\delta \ll t$, dòng chỉ chảy trong lớp mỏng dày $\delta$ ở mặt ngoài lõi ($w_i = 2\pi a$) và mặt trong vỏ ($w_o = 2\pi b$):
>
> $$R_{i,ac} = \frac{\ell}{2\pi a \sigma\delta} = 0.4152\ \Omega, \qquad R_{o,ac} = \frac{\ell}{2\pi b \sigma\delta} = 0.1384\ \Omega$$
>
> Tổng: $R_{ac} = 0.4152 + 0.1384 = 0.5536\ \Omega$ (sách dùng $\delta = 6.6\ \mu$m và làm tròn được $0.5484\ \Omega$), lớn gấp khoảng 154 lần $R_{dc}$!


### Bài 10.11: Tỉ số $R_{ac}/R_{dc}$ của dây nhôm (Bài tập 10.6)

#### Đề bài

Một dây nhôm ($\sigma = 3.5\times 10^7$ S/m, $\mu = \mu_0$) có đường kính $2.6$ mm. Hãy xác định tỉ số $R_{ac}/R_{dc}$ tại (a) 10 MHz và (b) 2 GHz. (Bài tập 10.6, trang 435)

> **Question #1: Tính $R_{ac}/R_{dc}$ tại 10 MHz**
>
> Dùng $\delta = 1/\sqrt{\pi f\mu_0\sigma}$ và công thức $R_{ac}/R_{dc} = a/(2\delta)$ với $a = 1.3$ mm.

> **Answer #1: Tính $R_{ac}/R_{dc}$ tại 10 MHz**
>
> $$\delta = \frac{1}{\sqrt{\pi(10^7)(4\pi\times 10^{-7})(3.5\times 10^7)}} = 26.90\ \mu\text{m} \ll a$$
>
> $$\frac{R_{ac}}{R_{dc}} = \frac{a}{2\delta} = \frac{1.3\times 10^{-3}}{2 \times 26.90\times 10^{-6}} = 24.16$$
>
> Khớp đáp số sách $24.16$.

> **Question #2: Tính $R_{ac}/R_{dc}$ tại 2 GHz**
>
> Lặp lại với $f = 2\times 10^9$ Hz (tần số tăng 200 lần thì $\delta$ giảm $\sqrt{200}$ lần).

> **Answer #2: Tính $R_{ac}/R_{dc}$ tại 2 GHz**
>
> $$\delta = \frac{1}{\sqrt{\pi(2\times 10^9)(4\pi\times 10^{-7})(3.5\times 10^7)}} = 1.902\ \mu\text{m}$$
>
> $$\frac{R_{ac}}{R_{dc}} = \frac{1.3\times 10^{-3}}{2 \times 1.902\times 10^{-6}} = 341.7$$
>
> Khớp đáp số sách $341.7$.


### Bài 10.12: Vectơ Poynting và công suất truyền qua mặt nghiêng (Ví dụ 10.7)

#### Đề bài

Trong một môi trường không từ tính ($\mu = \mu_0$, không tổn hao), điện trường cho bởi $\mathbf{E} = 4\sin(2\pi\times 10^7 t - 0.8x)\,\mathbf{a}_z$ V/m. Hãy tìm (a) $\varepsilon_r$ và $\eta$, (b) vectơ Poynting trung bình $\mathbf{P}_{ave}$, (c) tổng công suất truyền qua diện tích $100$ cm$^2$ trên mặt phẳng $2x + y = 5$. (Ví dụ 10.7, trang 438)

> **Question #1: Tính $\varepsilon_r$, $\eta$ và $\mathbf{P}_{ave}$**
>
> Từ $\omega = 2\pi\times 10^7$ rad/s và $\beta = 0.8$ rad/m, suy ra $\varepsilon_r, \eta$ rồi tính $\mathbf{P}_{ave} = \frac{E_0^2}{2\eta}\mathbf{a}_k$.

> **Answer #1: Tính $\varepsilon_r$, $\eta$ và $\mathbf{P}_{ave}$**
>
> - (a):
>
> $$\sqrt{\varepsilon_r} = \frac{\beta c}{\omega} = \frac{0.8 \times 3\times 10^8}{2\pi\times 10^7} = \frac{12}{\pi} = 3.820 \implies \varepsilon_r = 14.59$$
>
> $$\eta = \frac{120\pi}{12/\pi} = 10\pi^2 = 98.70\ \Omega$$
>
> - (b) Sóng truyền theo $+\mathbf{a}_x$, nên:
>
> $$\mathbf{P}_{ave} = \frac{E_0^2}{2\eta}\,\mathbf{a}_x = \frac{4^2}{2(10\pi^2)}\,\mathbf{a}_x = 81.06\,\mathbf{a}_x\ \text{mW/m}^2$$

> **Question #2: Tổng công suất qua $100$ cm$^2$ của mặt $2x + y = 5$**
>
> Tìm vectơ pháp tuyến đơn vị $\mathbf{a}_n$ của mặt phẳng $f(x,y) = 2x + y - 5 = 0$ rồi lấy $P = (\mathbf{P}_{ave}\cdot\mathbf{a}_n)S$.

> **Answer #2: Tổng công suất qua $100$ cm$^2$ của mặt $2x + y = 5$**
>
> $$\mathbf{a}_n = \frac{\nabla f}{|\nabla f|} = \frac{2\mathbf{a}_x + \mathbf{a}_y}{\sqrt{5}}$$
>
> Với $S = 100\ \text{cm}^2 = 10^{-2}\ \text{m}^2$:
>
> $$P_{ave} = \left(81.06\times 10^{-3}\right)\left(10^{-2}\right)\frac{2}{\sqrt{5}} = 725.0\ \mu\text{W}$$
>
> (Sách làm tròn $81$ mW/m$^2$ được $724.5\ \mu$W.)


### Bài 10.13: Công suất qua tấm vuông và đĩa tròn (Bài tập 10.7)

#### Đề bài

Trong không gian tự do, từ trường cho bởi $\mathbf{H} = 0.2\cos(\omega t - \beta x)\,\mathbf{a}_z$ A/m. Hãy tìm tổng công suất đi qua (a) tấm vuông cạnh $10$ cm nằm trên mặt phẳng $x + z = 1$, (b) đĩa tròn bán kính $5$ cm nằm trên mặt phẳng $x = 1$. (Bài tập 10.7, trang 440)

> **Question #1: Vectơ Poynting trung bình và công suất qua hai mặt**
>
> Tính $\mathbf{P}_{ave} = \frac{1}{2}\eta_0 H_0^2\mathbf{a}_x$ rồi chiếu lên pháp tuyến của từng mặt.

> **Answer #1: Vectơ Poynting trung bình và công suất qua hai mặt**
>
> Sóng truyền theo $+\mathbf{a}_x$ trong không gian tự do ($\eta_0 = 120\pi \approx 377\ \Omega$):
>
> $$\mathbf{P}_{ave} = \frac{1}{2}(377)(0.2)^2\,\mathbf{a}_x = 7.54\,\mathbf{a}_x\ \text{W/m}^2$$
>
> - (a) Mặt phẳng $x + z = 1$ có pháp tuyến $\mathbf{a}_n = \dfrac{\mathbf{a}_x + \mathbf{a}_z}{\sqrt{2}}$ và diện tích $S = 0.1^2 = 0.01\ \text{m}^2$:
>
> $$P_a = (7.54)(0.01)\frac{1}{\sqrt{2}} = 53.31\ \text{mW}$$
>
> *Lưu ý*: Đáp số sách ghi `0` (có thể do nhầm mặt phẳng $x+z=1$ thành $z=1$); với đề $x+z=1$, công suất đúng là $53.31$ mW.
>
> - (b) Đĩa tròn trên $x = 1$ có $\mathbf{a}_n = \mathbf{a}_x$ và diện tích $S = \pi(0.05)^2 = 7.854\times 10^{-3}\ \text{m}^2$:
>
> $$P_b = 7.54 \times 7.854\times 10^{-3} = 59.22\ \text{mW}$$
>
> Khớp đáp số sách $59.22$ mW.


### Bài 10.14: Phản xạ vuông góc giữa hai điện môi không tổn hao (Ví dụ 10.8)

#### Đề bài

Sóng phẳng $\mathbf{H}_i = 10\cos(10^8 t - \beta z)\,\mathbf{a}_x$ mA/m truyền trong không gian tự do ($z \le 0$) tới vuông góc một môi trường không tổn hao có $\varepsilon = 2\varepsilon_0$, $\mu = 8\mu_0$ chiếm vùng $z \ge 0$. Hãy tìm $\mathbf{H}_r$, $\mathbf{E}_r$, $\mathbf{H}_t$ và $\mathbf{E}_t$. (Ví dụ 10.8, trang 445)

> **Question #1: Tính $\beta_1, \beta_2, \eta_1, \eta_2, \Gamma, \tau$**
>
> Tính các tham số hai môi trường và hệ số phản xạ, truyền qua tại mặt phân cách $z = 0$.

> **Answer #1: Tính $\beta_1, \beta_2, \eta_1, \eta_2, \Gamma, \tau$**
>
> - Vùng 1 (không gian tự do): $\beta_1 = \dfrac{10^8}{3\times 10^8} = \dfrac{1}{3}$ rad/m, $\eta_1 = \eta_0 = 120\pi\ \Omega$.
> - Vùng 2 ($\varepsilon_r = 2, \mu_r = 8$):
>
> $$\beta_2 = \beta_1\sqrt{\mu_r\varepsilon_r} = \frac{1}{3}\sqrt{16} = \frac{4}{3}\ \text{rad/m}, \qquad \eta_2 = \eta_0\sqrt{\frac{\mu_r}{\varepsilon_r}} = 2\eta_0$$
>
> - Hệ số phản xạ và truyền qua:
>
> $$\Gamma = \frac{\eta_2 - \eta_1}{\eta_2 + \eta_1} = \frac{2\eta_0 - \eta_0}{2\eta_0 + \eta_0} = \frac{1}{3}, \qquad \tau = 1 + \Gamma = \frac{4}{3}$$

> **Question #2: Xác định các sóng tới, phản xạ và truyền qua**
>
> Từ $\mathbf{H}_i$ suy ra $\mathbf{E}_i$, rồi dùng $\Gamma, \tau$ để viết $\mathbf{E}_r, \mathbf{H}_r, \mathbf{E}_t, \mathbf{H}_t$.

> **Answer #2: Xác định các sóng tới, phản xạ và truyền qua**
>
> Hướng $\mathbf{a}_{Ei} = \mathbf{a}_{Hi} \times \mathbf{a}_{ki} = \mathbf{a}_x \times \mathbf{a}_z = -\mathbf{a}_y$ và $E_{i0} = \eta_1 H_{i0} = 10\eta_0$ mV/m:
>
> $$\mathbf{E}_i = -10\eta_0\cos\left(10^8 t - \frac{z}{3}\right)\mathbf{a}_y\ \text{mV/m}$$
>
> Sóng phản xạ (truyền theo $-\mathbf{a}_z$, $H_{r0}/H_{i0} = -\Gamma = -1/3$):
>
> $$\mathbf{E}_r = -\frac{10}{3}\eta_0\cos\left(10^8 t + \frac{z}{3}\right)\mathbf{a}_y\ \text{mV/m}, \qquad \mathbf{H}_r = -\frac{10}{3}\cos\left(10^8 t + \frac{z}{3}\right)\mathbf{a}_x\ \text{mA/m}$$
>
> Sóng truyền qua (truyền theo $+\mathbf{a}_z$, $H_{t0}/H_{i0} = \tau\eta_1/\eta_2 = 2/3$):
>
> $$\mathbf{E}_t = -\frac{40}{3}\eta_0\cos\left(10^8 t - \frac{4z}{3}\right)\mathbf{a}_y\ \text{mV/m}, \qquad \mathbf{H}_t = \frac{20}{3}\cos\left(10^8 t - \frac{4z}{3}\right)\mathbf{a}_x\ \text{mA/m}$$
>
> Kiểm tra biên tại $z = 0$: $E_i + E_r = -\frac{40}{3}\eta_0 = E_t$ và $H_i + H_r = \frac{20}{3} = H_t$ ✓.


### Bài 10.15: Sóng 5 GHz chiếu vuông góc vào điện môi (Bài tập 10.8)

#### Đề bài

Một sóng 5 GHz $\mathbf{E}_{is} = 10 e^{-j\beta z}\mathbf{a}_x$ V/m trong không gian tự do ($z < 0$) tới vuông góc một điện môi không tổn hao $\varepsilon = 4\varepsilon_0$, $\mu = \mu_0$ ($z > 0$). Hãy tìm sóng phản xạ $\mathbf{E}_{rs}$ và sóng truyền qua $\mathbf{E}_{ts}$. (Bài tập 10.8, trang 448)

> **Question #1: Tính $\Gamma, \tau, \beta_1, \beta_2$ và viết $\mathbf{E}_{rs}, \mathbf{E}_{ts}$**
>
> Áp dụng công thức $\Gamma, \tau$ cho $\eta_1 = \eta_0$, $\eta_2 = \eta_0/2$ và $f = 5$ GHz.

> **Answer #1: Tính $\Gamma, \tau, \beta_1, \beta_2$ và viết $\mathbf{E}_{rs}, \mathbf{E}_{ts}$**
>
> $$\eta_2 = \frac{\eta_0}{\sqrt{4}} = \frac{\eta_0}{2} \implies \Gamma = \frac{0.5 - 1}{0.5 + 1} = -\frac{1}{3}, \qquad \tau = 1 + \Gamma = \frac{2}{3}$$
>
> $$\beta_1 = \frac{2\pi(5\times 10^9)}{3\times 10^8} = \frac{100\pi}{3}\ \text{rad/m}, \qquad \beta_2 = 2\beta_1 = \frac{200\pi}{3}\ \text{rad/m}$$
>
> Do đó:
>
> $$\mathbf{E}_{rs} = -3.333\,e^{j\beta_1 z}\mathbf{a}_x\ \text{V/m}, \qquad \mathbf{E}_{ts} = 6.667\,e^{-j\beta_2 z}\mathbf{a}_x\ \text{V/m}$$
>
> Khớp đáp số sách.


### Bài 10.16: Phản xạ toàn phần trên tấm dẫn điện lý tưởng (Ví dụ 10.9)

#### Đề bài

Trong không khí, sóng phẳng phân cực elip $\mathbf{E}_i = 40\cos(\omega t - \beta z)\,\mathbf{a}_x + 30\sin(\omega t - \beta z)\,\mathbf{a}_y$ V/m tới vuông góc một tấm dẫn điện lý tưởng (PEC) tại $z = 0$. Hãy xác định (a) $\mathbf{H}_i$, (b) $\mathbf{E}_r$ và $\mathbf{H}_r$, (c) trường tổng $\mathbf{E}_1, \mathbf{H}_1, \mathbf{E}_2, \mathbf{H}_2$, (d) công suất trung bình $\mathbf{P}_{1,ave}, \mathbf{P}_{2,ave}$. (Ví dụ 10.9, trang 448)

> **Question #1: Tìm từ trường sóng tới $\mathbf{H}_i$**
>
> Dùng $\eta_0 = 120\pi\ \Omega$ và $\mathbf{a}_H = \mathbf{a}_z \times \mathbf{a}_E$ cho từng thành phần của $\mathbf{E}_i$.

> **Answer #1: Tìm từ trường sóng tới $\mathbf{H}_i$**
>
> - Từ $E_{ix}$: $\mathbf{a}_z \times \mathbf{a}_x = +\mathbf{a}_y$, biên độ $\dfrac{40}{120\pi} = \dfrac{1}{3\pi}$ A/m.
> - Từ $E_{iy}$: $\mathbf{a}_z \times \mathbf{a}_y = -\mathbf{a}_x$, biên độ $\dfrac{30}{120\pi} = \dfrac{1}{4\pi}$ A/m.
>
> $$\mathbf{H}_i = -\frac{1}{4\pi}\sin(\omega t - \beta z)\,\mathbf{a}_x + \frac{1}{3\pi}\cos(\omega t - \beta z)\,\mathbf{a}_y\ \text{A/m}$$
>
> *Lưu ý*: Trang 449 của Sadiku in nhầm đơn vị của $\mathbf{H}_i$ là `mA/m`; đơn vị đúng là **A/m** (vì $40/120\pi = 1/(3\pi)$ A/m).

> **Question #2: Sóng phản xạ, trường tổng và công suất trung bình**
>
> Với tấm PEC ($\eta_2 = 0 \Rightarrow \Gamma = -1, \tau = 0$), viết $\mathbf{E}_r, \mathbf{H}_r$, trường tổng hai vùng và $\mathbf{P}_{ave}$.

> **Answer #2: Sóng phản xạ, trường tổng và công suất trung bình**
>
> Sóng phản xạ (truyền theo $-\mathbf{a}_z$, $\mathbf{E}$ đảo dấu, $\mathbf{H}$ giữ dấu vì $-\Gamma = +1$):
>
> $$\mathbf{E}_r = -40\cos(\omega t + \beta z)\,\mathbf{a}_x - 30\sin(\omega t + \beta z)\,\mathbf{a}_y\ \text{V/m}$$
>
> $$\mathbf{H}_r = -\frac{1}{4\pi}\sin(\omega t + \beta z)\,\mathbf{a}_x + \frac{1}{3\pi}\cos(\omega t + \beta z)\,\mathbf{a}_y\ \text{A/m}$$
>
> - Vùng 1 ($z \le 0$): $\mathbf{E}_1 = \mathbf{E}_i + \mathbf{E}_r$, $\mathbf{H}_1 = \mathbf{H}_i + \mathbf{H}_r$ (sóng đứng thuần túy).
> - Vùng 2 ($z > 0$): $\mathbf{E}_2 = 0$, $\mathbf{H}_2 = 0$.
> - Công suất trung bình: $\mathbf{P}_{1,ave} = 0$, $\mathbf{P}_{2,ave} = 0$ (phản xạ toàn phần, không truyền năng lượng vào PEC).


### Bài 10.17: Phản xạ vuông góc từ điện môi vào môi trường tổn hao (Bài tập 10.9)

#### Đề bài

Sóng phẳng $\mathbf{E} = 50\sin(\omega t - 5x)\,\mathbf{a}_y$ V/m truyền trong môi trường không tổn hao ($\mu = 4\mu_0, \varepsilon = \varepsilon_0$) tới vuông góc mặt phân cách $x = 0$ với môi trường có tổn hao ($\mu = \mu_0, \varepsilon = 4\varepsilon_0, \sigma = 0.1$ S/m). Hãy tìm (a) $\Gamma$, $\tau$, $s$; (b) $\mathbf{E}_r$, $\mathbf{H}_r$; (c) $\mathbf{E}_t$, $\mathbf{H}_t$; (d) $\mathbf{P}_{ave}$ ở cả hai vùng. (Bài tập 10.9, trang 450)

> **Question #1: Tính $\omega, \eta_1, \gamma_2, \eta_2$ và các hệ số $\Gamma, \tau, s$**
>
> Từ $\beta_1 = 5$ rad/m suy ra $\omega$, rồi tính tham số vùng 2 và $\Gamma, \tau, s$.

> **Answer #1: Tính $\omega, \eta_1, \gamma_2, \eta_2$ và các hệ số $\Gamma, \tau, s$**
>
> - Vùng 1: $\omega = \dfrac{\beta_1 c}{\sqrt{\mu_{r1}\varepsilon_{r1}}} = \dfrac{5 \times 3\times 10^8}{2} = 7.5\times 10^8$ rad/s; $\eta_1 = 120\pi\sqrt{4} = 240\pi = 754.0\ \Omega$.
> - Vùng 2 ($\sigma_2 = 0.1$ S/m, $\varepsilon_2 = 4\varepsilon_0$, $\mu_2 = \mu_0$):
>
> $$\gamma_2 = \sqrt{j\omega\mu_2(\sigma_2 + j\omega\varepsilon_2)} = 6.021 + j7.826\ \text{m}^{-1}$$
>
> $$\eta_2 = \sqrt{\frac{j\omega\mu_2}{\sigma_2 + j\omega\varepsilon_2}} = 95.45\angle 37.57^\circ\ \Omega$$
>
> - Hệ số phản xạ, truyền qua và SWR:
>
> $$\Gamma = \frac{\eta_2 - \eta_1}{\eta_2 + \eta_1} = 0.8186\angle 171.08^\circ, \qquad \tau = \frac{2\eta_2}{\eta_2 + \eta_1} = 0.2295\angle 33.56^\circ$$
>
> $$s = \frac{1 + |\Gamma|}{1 - |\Gamma|} = \frac{1.8186}{0.1814} = 10.03$$
>
> Khớp đáp số sách ($0.8186\angle 171.1^\circ$, $0.2295\angle 33.56^\circ$, $10.025$).

> **Question #2: Viết $\mathbf{E}_r, \mathbf{H}_r$ và $\mathbf{E}_t, \mathbf{H}_t$**
>
> Dùng quy tắc hướng $\mathbf{a}_H = \mathbf{a}_k \times \mathbf{a}_E$ (với tới/truyền $\mathbf{a}_k = \mathbf{a}_x$, phản xạ $\mathbf{a}_k = -\mathbf{a}_x$).

> **Answer #2: Viết $\mathbf{E}_r, \mathbf{H}_r$ và $\mathbf{E}_t, \mathbf{H}_t$**
>
> - Phản xạ ($\mathbf{a}_{Hr} = (-\mathbf{a}_x)\times\mathbf{a}_y = -\mathbf{a}_z$; $E_{r0} = 50(0.8186) = 40.93$ V/m; $H_{r0} = 40.93/754.0 = 54.29$ mA/m):
>
> $$\mathbf{E}_r = 40.93\sin(\omega t + 5x + 171.08^\circ)\,\mathbf{a}_y\ \text{V/m}$$
>
> $$\mathbf{H}_r = -54.29\sin(\omega t + 5x + 171.08^\circ)\,\mathbf{a}_z\ \text{mA/m}$$
>
> *(Sách in nhầm `171.9°` ở câu b dù câu a ghi `171.1°`.)*
>
> - Truyền qua ($\mathbf{a}_{Ht} = \mathbf{a}_x\times\mathbf{a}_y = +\mathbf{a}_z$; $E_{t0} = 50(0.2295) = 11.48$ V/m; $H_{t0} = 11.48/95.45 = 120.2$ mA/m; pha $\mathbf{H}_t$: $33.56^\circ - 37.57^\circ = -4.01^\circ$):
>
> $$\mathbf{E}_t = 11.48\,e^{-6.021x}\sin(\omega t - 7.826x + 33.56^\circ)\,\mathbf{a}_y\ \text{V/m}$$
>
> $$\mathbf{H}_t = 120.2\,e^{-6.021x}\sin(\omega t - 7.826x - 4.01^\circ)\,\mathbf{a}_z\ \text{mA/m}$$

> **Question #3: Vectơ Poynting trung bình ở hai vùng**
>
> Tính $\mathbf{P}_{1,ave} = \mathbf{P}_{i,ave} + \mathbf{P}_{r,ave}$ và $\mathbf{P}_{2,ave}$, rồi kiểm tra bảo toàn công suất tại $x = 0$.

> **Answer #3: Vectơ Poynting trung bình ở hai vùng**
>
> - Vùng 1:
>
> $$\mathbf{P}_{1,ave} = \frac{E_{i0}^2}{2\eta_1}(1 - |\Gamma|^2)\,\mathbf{a}_x = \frac{50^2}{2(754.0)}(1 - 0.8186^2)\,\mathbf{a}_x = 0.5469\,\mathbf{a}_x\ \text{W/m}^2$$
>
> - Vùng 2:
>
> $$\mathbf{P}_{2,ave} = \frac{E_{t0}^2}{2|\eta_2|} e^{-2\alpha_2 x}\cos\theta_{\eta_2}\,\mathbf{a}_x = \frac{11.48^2}{2(95.45)} e^{-12.04x}\cos 37.57^\circ\,\mathbf{a}_x = 0.5469\,e^{-12.04x}\,\mathbf{a}_x\ \text{W/m}^2$$
>
> Tại $x = 0$, $P_{1,ave} = P_{2,ave} = 0.5469$ W/m$^2$ (bảo toàn công suất ✓). Khớp đáp số sách.


### Bài 10.18: Sóng phẳng xiên góc trong không gian tự do (Ví dụ 10.10)

#### Đề bài

Một sóng phẳng trong không gian tự do có dạng phasor $\mathbf{E}_s = 100 e^{j(0.866y + 0.5z)}\mathbf{a}_x$ V/m. Hãy xác định (a) $\omega$ và $\lambda$, (b) từ trường $\mathbf{H}_s$, (c) vectơ Poynting trung bình $\mathbf{P}_{ave}$. (Ví dụ 10.10, trang 458)

> **Question #1: Xác định vectơ sóng, chiều truyền, $\omega$ và $\lambda$**
>
> So sánh $e^{j(0.866y + 0.5z)}$ với $e^{-j\mathbf{k}\cdot\mathbf{r}}$ để rút ra $\mathbf{k}$, hướng truyền, $\omega$ và $\lambda$.

> **Answer #1: Xác định vectơ sóng, chiều truyền, $\omega$ và $\lambda$**
>
> Viết lại $e^{j(0.866y + 0.5z)} = e^{-j(-0.866y - 0.5z)}$, nên vectơ sóng **theo hướng truyền** là:
>
> $$\mathbf{k} = -0.866\,\mathbf{a}_y - 0.5\,\mathbf{a}_z\ \text{rad/m}$$
>
> Độ lớn $k = \sqrt{0.866^2 + 0.5^2} = 1$ rad/m. Trong không gian tự do:
>
> $$\omega = kc = 3\times 10^8\ \text{rad/s}, \qquad \lambda = \frac{2\pi}{k} = 2\pi = 6.283\ \text{m}$$

> **Question #2: Từ trường $\mathbf{H}_s$ và vectơ Poynting $\mathbf{P}_{ave}$**
>
> Dùng $\mathbf{H}_s = \dfrac{1}{\omega\mu_0}\mathbf{k}\times\mathbf{E}_s$ và $\mathbf{P}_{ave} = \dfrac{1}{2}\operatorname{Re}(\mathbf{E}_s\times\mathbf{H}_s^*)$.

> **Answer #2: Từ trường $\mathbf{H}_s$ và vectơ Poynting $\mathbf{P}_{ave}$**
>
> $$\mathbf{H}_s = \frac{\mathbf{a}_k \times \mathbf{E}_s}{\eta_0} = \frac{(-0.866\mathbf{a}_y - 0.5\mathbf{a}_z)\times 100\mathbf{a}_x}{120\pi}\,e^{j(0.866y + 0.5z)}$$
>
> Với $\mathbf{a}_y\times\mathbf{a}_x = -\mathbf{a}_z$ và $\mathbf{a}_z\times\mathbf{a}_x = +\mathbf{a}_y$:
>
> $$\mathbf{H}_s = (-132.6\,\mathbf{a}_y + 229.7\,\mathbf{a}_z)\,e^{j(0.866y + 0.5z)}\ \text{mA/m}$$
>
> Vectơ Poynting trung bình (hướng theo $\mathbf{a}_k$):
>
> $$\mathbf{P}_{ave} = \frac{100^2}{2(120\pi)}\mathbf{a}_k = 13.26(-0.866\mathbf{a}_y - 0.5\mathbf{a}_z) = -11.49\,\mathbf{a}_y - 6.631\,\mathbf{a}_z\ \text{W/m}^2$$
>
> *Lưu ý*: Bản in Sadiku trang 458 mắc hai lỗi ở ví dụ này: (1) bỏ sót dấu trừ chiều truyền sóng khi viết $\mathbf{k} = +(0.866\mathbf{a}_y + 0.5\mathbf{a}_z)$, và (2) viết sai độ lớn $\mathbf{H}_s$ nhỏ đi 100 lần (`1.33 ay - 2.3 az mA/m` thay vì `-132.6 ay + 229.7 az mA/m`).


### Bài 10.19: Sóng phẳng xiên góc có $\mathbf{E}$ gồm hai thành phần (Bài tập 10.10)

#### Đề bài

Trong không gian tự do, $\mathbf{E} = (10\mathbf{a}_y + 5\mathbf{a}_z)\cos(\omega t + 2y - 4z)$ V/m. Hãy xác định (a) $\omega$ và $\lambda$, (b) từ trường $\mathbf{H}$, (c) $\mathbf{P}_{ave}$. (Bài tập 10.10, trang 459)

> **Question #1: Vectơ sóng $\mathbf{k}$, tần số góc $\omega$ và bước sóng $\lambda$**
>
> Đưa pha $(\omega t + 2y - 4z)$ về dạng $(\omega t - \mathbf{k}\cdot\mathbf{r})$ để xác định $\mathbf{k}$, kiểm tra $\mathbf{k}\cdot\mathbf{E} = 0$, và tính $\omega, \lambda$.

> **Answer #1: Vectơ sóng $\mathbf{k}$, tần số góc $\omega$ và bước sóng $\lambda$**
>
> $$\mathbf{k} = -2\mathbf{a}_y + 4\mathbf{a}_z\ \text{rad/m}$$
>
> Kiểm tra tính trực giao: $\mathbf{k}\cdot\mathbf{E}_0 = (-2)(10) + (4)(5) = 0$ ✓. Độ lớn $k = \sqrt{(-2)^2 + 4^2} = \sqrt{20} = 4.472$ rad/m:
>
> $$\omega = kc = 4.472 \times 3\times 10^8 = 1.342\times 10^9\ \text{rad/s}, \qquad \lambda = \frac{2\pi}{k} = 1.405\ \text{m}$$
>
> Khớp đáp số sách.

> **Question #2: Từ trường $\mathbf{H}$ và vectơ Poynting $\mathbf{P}_{ave}$**
>
> Tính $\mathbf{H} = \dfrac{1}{\omega\mu_0}\mathbf{k}\times\mathbf{E}$ và $\mathbf{P}_{ave} = \dfrac{|\mathbf{E}_0|^2}{2\eta_0}\mathbf{a}_k$.

> **Answer #2: Từ trường $\mathbf{H}$ và vectơ Poynting $\mathbf{P}_{ave}$**
>
> $$\mathbf{k}\times\mathbf{E}_0 = (-2\mathbf{a}_y + 4\mathbf{a}_z)\times(10\mathbf{a}_y + 5\mathbf{a}_z) = (-10 - 40)\mathbf{a}_x = -50\mathbf{a}_x$$
>
> $$\mathbf{H}_0 = \frac{-50}{(1.342\times 10^9)(4\pi\times 10^{-7})}\mathbf{a}_x = -29.66\,\mathbf{a}_x\ \text{mA/m}$$
>
> $$\mathbf{H} = -29.66\cos(1.342\times 10^9 t + 2y - 4z)\,\mathbf{a}_x\ \text{mA/m}$$
>
> Với $|\mathbf{E}_0|^2 = 10^2 + 5^2 = 125$:
>
> $$\mathbf{P}_{ave} = \frac{125}{2(120\pi)}\cdot\frac{-2\mathbf{a}_y + 4\mathbf{a}_z}{\sqrt{20}} = -0.07414\,\mathbf{a}_y + 0.1483\,\mathbf{a}_z\ \text{W/m}^2$$
>
> Khớp đáp số sách.


### Bài 10.20: Tới xiên góc phân cực vuông góc (Ví dụ 10.11)

#### Đề bài

Một sóng phẳng trong không khí ($z < 0$) có $\mathbf{E}_i = 8\cos(\omega t - 4x - 3z)\,\mathbf{a}_y$ V/m chiếu tới một tấm điện môi ($\mu_r = 1$, $\varepsilon_r = 2.5$, $\sigma = 0$) chiếm vùng $z \ge 0$. Hãy tìm (a) $\omega$ và kiểu phân cực, (b) góc tới $\theta_i$, (c) sóng phản xạ $\mathbf{E}_r$, (d) sóng truyền qua $\mathbf{E}_t$ và $\mathbf{H}_t$. (Ví dụ 10.11, trang 459)

> **Question #1: Tần số góc $\omega$, kiểu phân cực và góc tới $\theta_i$**
>
> Từ $\mathbf{k}_i = 4\mathbf{a}_x + 3\mathbf{a}_z$ và $\mathbf{E}_i \parallel \mathbf{a}_y$, xác định $\omega$, phân cực và $\theta_i$.

> **Answer #1: Tần số góc $\omega$, kiểu phân cực và góc tới $\theta_i$**
>
> - $k_i = \sqrt{4^2 + 3^2} = 5$ rad/m $\Rightarrow \omega = k_i c = 15\times 10^8$ rad/s.
> - Mặt phẳng tới là mặt $xz$ (chứa $\mathbf{k}_i$ và pháp tuyến $\mathbf{a}_z$), mà $\mathbf{E}_i$ dọc $\mathbf{a}_y$ nên vuông góc với mặt phẳng tới $\Rightarrow$ **phân cực vuông góc ($\perp$, TE)**.
> - Góc tới: $\tan\theta_i = \dfrac{k_{ix}}{k_{iz}} = \dfrac{4}{3} \implies \theta_i = 53.13^\circ$.

> **Question #2: Góc khúc xạ $\theta_t$, $\Gamma_\perp$, và sóng phản xạ $\mathbf{E}_r$**
>
> Dùng định luật Snell tìm $\theta_t$ và công thức Fresnel cho phân cực vuông góc tìm $\Gamma_\perp$, $\mathbf{E}_r$.

> **Answer #2: Góc khúc xạ $\theta_t$, $\Gamma_\perp$, và sóng phản xạ $\mathbf{E}_r$**
>
> $$\sin\theta_t = \frac{\sin 53.13^\circ}{\sqrt{2.5}} \implies \theta_t = 30.40^\circ$$
>
> Với $\eta_1 = 377\ \Omega$ và $\eta_2 = \dfrac{377}{\sqrt{2.5}} = 238.43\ \Omega$:
>
> $$\Gamma_\perp = \frac{\eta_2\cos\theta_i - \eta_1\cos\theta_t}{\eta_2\cos\theta_i + \eta_1\cos\theta_t} = \frac{238.43\cos 53.13^\circ - 377\cos 30.40^\circ}{238.43\cos 53.13^\circ + 377\cos 30.40^\circ} = -0.3889$$
>
> *(Ghi chú: Sadiku trang 461 in nhầm `cos 35.13°` ở tử số nhưng vẫn ra đúng kết quả `-0.389`.)*
>
> Vectơ sóng phản xạ $\mathbf{k}_r = 4\mathbf{a}_x - 3\mathbf{a}_z$, $E_{r0} = -0.3889 \times 8 = -3.112$ V/m:
>
> $$\mathbf{E}_r = -3.112\cos(15\times 10^8 t - 4x + 3z)\,\mathbf{a}_y\ \text{V/m}$$

> **Question #3: Sóng truyền qua $\mathbf{E}_t$ và $\mathbf{H}_t$**
>
> Tính $\mathbf{k}_t$, $\tau_\perp = 1 + \Gamma_\perp$ rồi suy ra $\mathbf{E}_t$ và $\mathbf{H}_t = \dfrac{1}{\omega\mu_0}\mathbf{k}_t\times\mathbf{E}_t$.

> **Answer #3: Sóng truyền qua $\mathbf{E}_t$ và $\mathbf{H}_t$**
>
> $$k_t = k_i\sqrt{\varepsilon_{r2}} = 5\sqrt{2.5} = 7.906\ \text{rad/m}$$
>
> Phối hợp pha: $k_{tx} = k_{ix} = 4$ rad/m $\Rightarrow k_{tz} = \sqrt{k_t^2 - k_{tx}^2} = \sqrt{62.5 - 16} = 6.819$ rad/m.
>
> $$\tau_\perp = 1 + \Gamma_\perp = 0.6111 \implies E_{t0} = 8 \times 0.6111 = 4.888\ \text{V/m}$$
>
> $$\mathbf{E}_t = 4.888\cos(15\times 10^8 t - 4x - 6.819z)\,\mathbf{a}_y\ \text{V/m}$$
>
> $$\mathbf{H}_t = \frac{(4\mathbf{a}_x + 6.819\mathbf{a}_z)\times 4.888\mathbf{a}_y}{(15\times 10^8)(4\pi\times 10^{-7})}\cos(\dots) = (-17.68\,\mathbf{a}_x + 10.37\,\mathbf{a}_z)\cos(15\times 10^8 t - 4x - 6.819z)\ \text{mA/m}$$


### Bài 10.21: Tới xiên góc phân cực song song và góc Brewster (Bài tập 10.11)

#### Đề bài

Sóng phẳng ở Bài tập 10.10: $\mathbf{E}_i = (10\mathbf{a}_y + 5\mathbf{a}_z)\cos(\omega t + 2y - 4z)$ V/m trong không gian tự do ($z < 0$) chiếu tới một điện môi ($\sigma = 0, \varepsilon = 4\varepsilon_0, \mu = \mu_0$) ở vùng $z \ge 0$. Hãy tìm (a) $\theta_i$, $\theta_r$, $\theta_t$; (b) $\Gamma$ và $\tau$; (c) điện trường tổng trong không gian tự do; (d) điện trường tổng trong điện môi; (e) góc Brewster $\theta_B$. (Bài tập 10.11, trang 462)

> **Question #1: Góc tới, phản xạ, khúc xạ và góc Brewster**
>
> Từ $\mathbf{k}_i = -2\mathbf{a}_y + 4\mathbf{a}_z$ và mặt phân cách $z = 0$ ($\varepsilon_r = 4$), xác định phân cực, $\theta_i, \theta_r, \theta_t$ và $\theta_B$.

> **Answer #1: Góc tới, phản xạ, khúc xạ và góc Brewster**
>
> Cả $\mathbf{k}_i$ và $\mathbf{E}_i$ đều nằm trong mặt phẳng tới $yz$ $\Rightarrow$ **phân cực song song ($\parallel$, TM)**.
>
> - (a) $\tan\theta_i = \dfrac{|k_{iy}|}{k_{iz}} = \dfrac{2}{4} = 0.5 \implies \theta_i = \theta_r = 26.57^\circ$.
>
> $$\sin\theta_t = \frac{\sin 26.57^\circ}{\sqrt{4}} = 0.2236 \implies \theta_t = 12.92^\circ$$
>
> - (e) Vì hai môi trường không từ tính ($\mu_1 = \mu_2 = \mu_0$):
>
> $$\tan\theta_{B\parallel} = \sqrt{\frac{\varepsilon_2}{\varepsilon_1}} = \sqrt{4} = 2 \implies \theta_{B\parallel} = 63.43^\circ$$
>
> Khớp đáp số sách.

> **Question #2: Hệ số Fresnel $\Gamma_\parallel$, $\tau_\parallel$ và điện trường tổng hai vùng**
>
> Tính $\Gamma_\parallel, \tau_\parallel$, rồi dùng điều kiện $\mathbf{k}\cdot\mathbf{E} = 0$ và liên tục $E_y$ tại $z = 0$ để viết $\mathbf{E}_r$, $\mathbf{E}_t$ và trường tổng.

> **Answer #2: Hệ số Fresnel $\Gamma_\parallel$, $\tau_\parallel$ và điện trường tổng hai vùng**
>
> Với $\eta_1 = 377\ \Omega$, $\eta_2 = 188.5\ \Omega$:
>
> $$\Gamma_\parallel = \frac{\eta_2\cos\theta_t - \eta_1\cos\theta_i}{\eta_2\cos\theta_t + \eta_1\cos\theta_i} = \frac{188.5\cos 12.92^\circ - 377\cos 26.57^\circ}{188.5\cos 12.92^\circ + 377\cos 26.57^\circ} = -0.2946$$
>
> $$\tau_\parallel = \frac{2\eta_2\cos\theta_i}{\eta_2\cos\theta_t + \eta_1\cos\theta_i} = 0.6473$$
>
> - **Sóng phản xạ** ($\mathbf{k}_r = -2\mathbf{a}_y - 4\mathbf{a}_z$): $E_{ry} = \Gamma_\parallel E_{iy} = -2.946$ V/m; từ $\mathbf{k}_r\cdot\mathbf{E}_r = 0$: $(-2)(-2.946) - 4 E_{rz} = 0 \implies E_{rz} = +1.473$ V/m. Vậy điện trường tổng trong vùng $z < 0$ là:
>
> $$\mathbf{E}_1 = (10\mathbf{a}_y + 5\mathbf{a}_z)\cos(\omega t + 2y - 4z) + (-2.946\mathbf{a}_y + 1.473\mathbf{a}_z)\cos(\omega t + 2y + 4z)\ \text{V/m}$$
>
> - **Sóng truyền qua** ($k_t = 2k_i = 8.944$, $k_{ty} = -2$, $k_{tz} = \sqrt{80 - 4} = 8.718$ rad/m): liên tục $E_y$ tại $z = 0$ cho $E_{ty} = E_{iy} + E_{ry} = 10 - 2.946 = 7.054$ V/m; từ $\mathbf{k}_t\cdot\mathbf{E}_t = 0$: $(-2)(7.054) + 8.718 E_{tz} = 0 \implies E_{tz} = 1.618$ V/m. Vậy điện trường tổng trong vùng $z \ge 0$ là:
>
> $$\mathbf{E}_2 = (7.054\mathbf{a}_y + 1.618\mathbf{a}_z)\cos(\omega t + 2y - 8.718z)\ \text{V/m}$$
>
> Kiểm tra lại: $|\mathbf{E}_{t0}| = \sqrt{7.054^2 + 1.618^2} = 7.237 = 0.6473\sqrt{10^2 + 5^2}$ ✓. Khớp đáp số sách.
