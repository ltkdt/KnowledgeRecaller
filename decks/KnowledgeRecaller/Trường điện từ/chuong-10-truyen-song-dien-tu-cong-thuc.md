# Trường điện từ

## Chương 10: Truyền sóng điện từ (Electromagnetic Wave Propagation) — Trình bày công thức


### Bài 10.1: Phương trình sóng tổng quát và các thông số đặc trưng

#### Đề bài

Trình bày công thức: phương trình sóng vô hướng 1 chiều, nghiệm sóng điều hòa theo thời gian, các thông số biên độ, tần số góc, hằng số pha, bước sóng, vận tốc sóng và phổ điện từ (Mục 10.1–10.2, trang 410–415).

> **Question #1: Phương trình sóng 1 chiều và nghiệm tổng quát**
>
> Viết phương trình sóng vô hướng 1 chiều cho điện trường $E$ và ý nghĩa hai thành phần nghiệm tiến, lùi dọc trục $z$.

> **Answer #1: Phương trình sóng 1 chiều và nghiệm tổng quát**
>
> Phương trình sóng vô hướng 1 chiều (giả thiết môi trường tuyến tính, đẳng hướng, đồng nhất, không có nguồn):
>
> $$\frac{\partial^2 E}{\partial t^2} - u^2 \frac{\partial^2 E}{\partial z^2} = 0$$
>
> Nghiệm tổng quát gồm hai sóng truyền ngược chiều dọc trục $z$ với vận tốc $u$:
>
> $$E(z, t) = f(z - ut) + g(z + ut)$$
>
> - $f(z - ut)$ (hay $\cos(\omega t - \beta z)$): sóng truyền theo chiều **$+z$** (dấu hai số hạng $t$ và $z$ **trái dấu**).
> - $g(z + ut)$ (hay $\cos(\omega t + \beta z)$): sóng truyền theo chiều **$-z$** (dấu hai số hạng $t$ và $z$ **cùng dấu**).
>
> *Lưu ý*: Trong bản in Sadiku trang 411, phương trình (10.2a)–(10.2b) gán nhầm chỉ số trên $E^-, E^+$ ngược chiều; quy tắc đúng (khớp mục 3 trang 414) là trái dấu $\Rightarrow +z$, cùng dấu $\Rightarrow -z$.

> **Question #2: Các thông số cơ bản của sóng điều hòa**
>
> Viết dạng sóng điều hòa theo trục $+z$ và các hệ thức liên hệ giữa $\omega$, $f$, $T$, $\beta$, $\lambda$ và $u$.

> **Answer #2: Các thông số cơ bản của sóng điều hòa**
>
> Dạng sóng điều hòa (tính từ $E(z,t) = A\sin(\omega t - \beta z)$ hoặc $\cos(\omega t - \beta z)$):
>
> - Tần số góc, chu kỳ, tần số: $\omega = 2\pi f = \dfrac{2\pi}{T}$ (rad/s).
> - Hằng số pha (số sóng): $\beta = \dfrac{2\pi}{\lambda}$ (rad/m).
> - Vận tốc pha của sóng:
>
> $$u = \frac{dz}{dt} = \frac{\omega}{\beta} = f\lambda$$
>
> Độ lệch pha tại cùng thời điểm giữa hai điểm cách nhau $\Delta z$ là $\Delta\phi = \beta\,\Delta z = \dfrac{2\pi}{\lambda}\Delta z$.

> **Question #3: Phổ điện từ cơ bản**
>
> Nêu thứ tự các dải sóng điện từ từ tần số thấp đến cao theo Bảng 10.1 (trang 415).

> **Answer #3: Phổ điện từ cơ bản**
>
> | Dải phổ | Tần số xấp xỉ |
> |---|---|
> | Radio AM | 535–1605 kHz |
> | Sóng ngắn (Short-wave) | 3–26 MHz |
> | TV VHF / FM | 54–216 MHz |
> | TV UHF | 470–806 MHz |
> | Vi ba (Microwave) | 3–300 GHz |
> | Hồng ngoại (Infrared) | $10^3$–$10^4$ GHz |
> | Ánh sáng khả kiến | $10^5$–$10^6$ GHz |
> | Tử ngoại (Ultraviolet) | $10^6$–$10^8$ GHz |
> | Tia X | $10^8$–$10^9$ GHz |
> | Tia Gamma | $10^{10}$–$10^{13}$ GHz |
> | Tia vũ trụ (Cosmic rays) | $\ge 10^{14}$ GHz |
>
> Tất cả sóng EM đều truyền với cùng vận tốc $c \approx 3\times 10^8$ m/s trong chân không ($u = f\lambda = c$).


### Bài 10.2: Truyền sóng phẳng trong điện môi có tổn hao (trường hợp tổng quát)

#### Đề bài

Trình bày công thức: phương trình Helmholtz dạng phasor, hằng số truyền $\gamma = \alpha + j\beta$, trở kháng sóng nội $\eta$, góc tổn hao $\tan\theta$ và độ điện thẩm phức $\varepsilon_c$ trong môi trường có tổn hao ($\sigma \ne 0$, $\varepsilon$, $\mu$, $\rho_v = 0$) (Mục 10.3, trang 417–422).

> **Question #1: Hệ phương trình Maxwell và phương trình Helmholtz dạng phasor**
>
> Viết hệ phương trình Maxwell dạng phasor (với thừa số $e^{j\omega t}$) và suy ra phương trình Helmholtz cho $\mathbf{E}_s$, $\mathbf{H}_s$.

> **Answer #1: Hệ phương trình Maxwell và phương trình Helmholtz dạng phasor**
>
> Trong môi trường đồng nhất, đẳng hướng, không có điện tích tự do ($\rho_v = 0$):
>
> $$\nabla\cdot\mathbf{E}_s = 0, \qquad \nabla\cdot\mathbf{H}_s = 0$$
>
> $$\nabla\times\mathbf{E}_s = -j\omega\mu\mathbf{H}_s, \qquad \nabla\times\mathbf{H}_s = (\sigma + j\omega\varepsilon)\mathbf{E}_s$$
>
> Lấy curl phương trình thứ ba và dùng $\nabla\times(\nabla\times\mathbf{A}) = \nabla(\nabla\cdot\mathbf{A}) - \nabla^2\mathbf{A}$ thu được phương trình Helmholtz vectơ:
>
> $$\nabla^2\mathbf{E}_s - \gamma^2\mathbf{E}_s = 0, \qquad \nabla^2\mathbf{H}_s - \gamma^2\mathbf{H}_s = 0$$
>
> trong đó hằng số truyền $\gamma$ định nghĩa bởi:
>
> $$\gamma^2 = j\omega\mu(\sigma + j\omega\varepsilon), \qquad \gamma = \alpha + j\beta$$

> **Question #2: Hằng số suy hao $\alpha$ và hằng số pha $\beta$ tổng quát**
>
> Viết công thức tính $\alpha$ (Np/m) và $\beta$ (rad/m) theo $\omega, \mu, \varepsilon, \sigma$, và quy đổi giữa Np và dB.

> **Answer #2: Hằng số suy hao $\alpha$ và hằng số pha $\beta$ tổng quát**
>
> Từ $\gamma^2 = (\alpha^2 - \beta^2) + j2\alpha\beta = -\omega^2\mu\varepsilon + j\omega\mu\sigma$, giải hệ $\beta^2 - \alpha^2 = \omega^2\mu\varepsilon$ và $\alpha^2 + \beta^2 = \omega\mu\sqrt{\sigma^2 + \omega^2\varepsilon^2}$:
>
> $$\alpha = \omega\sqrt{\frac{\mu\varepsilon}{2}\left[\sqrt{1 + \left(\frac{\sigma}{\omega\varepsilon}\right)^2} - 1\right]}\ \text{(Np/m)}$$
>
> $$\beta = \omega\sqrt{\frac{\mu\varepsilon}{2}\left[\sqrt{1 + \left(\frac{\sigma}{\omega\varepsilon}\right)^2} + 1\right]}\ \text{(rad/m)}$$
>
> Quy đổi đơn vị suy hao (cho biên độ trường):
>
> $$1\ \text{Np} = 20\log_{10} e = 8.686\ \text{dB}$$
>
> Vận tốc pha $u = \omega/\beta$, bước sóng $\lambda = 2\pi/\beta$.

> **Question #3: Biểu thức trường $\mathbf{E}, \mathbf{H}$ và trở kháng nội $\eta$**
>
> Với sóng phẳng đều phân cực theo $x$ truyền theo $+z$ trong môi trường tổn hao, viết $\mathbf{E}(z,t)$, $\mathbf{H}(z,t)$ và công thức mô-đun, pha của trở kháng nội $\eta$.

> **Answer #3: Biểu thức trường $\mathbf{E}, \mathbf{H}$ và trở kháng nội $\eta$**
>
> $$\mathbf{E}(z, t) = E_0 e^{-\alpha z}\cos(\omega t - \beta z)\,\mathbf{a}_x$$
>
> $$\mathbf{H}(z, t) = \frac{E_0}{|\eta|} e^{-\alpha z}\cos(\omega t - \beta z - \theta_\eta)\,\mathbf{a}_y$$
>
> với trở kháng nội phức $\eta = \dfrac{E_0}{H_0} = |\eta|\angle\theta_\eta = |\eta|e^{j\theta_\eta}$:
>
> $$\eta = \sqrt{\frac{j\omega\mu}{\sigma + j\omega\varepsilon}}$$
>
> $$|\eta| = \frac{\sqrt{\mu/\varepsilon}}{\left[1 + \left(\dfrac{\sigma}{\omega\varepsilon}\right)^2\right]^{1/4}}, \qquad \tan 2\theta_\eta = \frac{\sigma}{\omega\varepsilon}, \qquad 0 \le \theta_\eta \le 45^\circ$$
>
> Do $\theta_\eta \ge 0$, điện trường $\mathbf{E}$ luôn **sớm pha** hơn từ trường $\mathbf{H}$ một góc $\theta_\eta$. Hệ thức liên hệ trực tiếp hữu ích: $\dfrac{\alpha}{\beta} = \tan\theta_\eta$.

> **Question #4: Tang góc tổn hao $\tan\theta$ và độ điện thẩm phức $\varepsilon_c$**
>
> Định nghĩa $\tan\theta$ (loss tangent), quan hệ với $\theta_\eta$, và viết độ điện thẩm phức $\varepsilon_c = \varepsilon' - j\varepsilon''$.

> **Answer #4: Tang góc tổn hao $\tan\theta$ và độ điện thẩm phức $\varepsilon_c$**
>
> Tỉ số độ lớn giữa mật độ dòng dẫn và mật độ dòng dịch chuyển là tang góc tổn hao:
>
> $$\tan\theta = \frac{|\mathbf{J}_s|}{|\mathbf{J}_{ds}|} = \frac{|\sigma\mathbf{E}_s|}{|j\omega\varepsilon\mathbf{E}_s|} = \frac{\sigma}{\omega\varepsilon}, \qquad \theta = 2\theta_\eta$$
>
> Viết lại phương trình Maxwell thứ tư:
>
> $$\nabla\times\mathbf{H}_s = j\omega\varepsilon\left(1 - j\frac{\sigma}{\omega\varepsilon}\right)\mathbf{E}_s = j\omega\varepsilon_c\mathbf{E}_s$$
>
> với độ điện thẩm phức $\varepsilon_c = \varepsilon' - j\varepsilon''$, trong đó $\varepsilon' = \varepsilon$ và $\varepsilon'' = \sigma/\omega$, nên $\tan\theta = \varepsilon''/\varepsilon'$.
>
> - $\tan\theta \ll 1$ ($\sigma \ll \omega\varepsilon$): điện môi tốt (ít tổn hao).
> - $\tan\theta \gg 1$ ($\sigma \gg \omega\varepsilon$): chất dẫn điện tốt.
>
> Vì phụ thuộc vào $\omega$, cùng một vật liệu có thể là chất dẫn tốt ở tần số thấp nhưng lại là điện môi tốt ở tần số rất cao.


### Bài 10.3: Các trường hợp môi trường đặc biệt và hiệu ứng bề mặt (Skin Effect)

#### Đề bài

Trình bày công thức: tham số truyền sóng trong điện môi không tổn hao, không gian tự do, chất dẫn điện tốt; quy tắc bàn tay phải $\mathbf{a}_k, \mathbf{a}_E, \mathbf{a}_H$; độ sâu xuyên thấu $\delta$ và điện trở xoay chiều $R_{ac}$ (Mục 10.4–10.6, trang 423–428).

> **Question #1: Điện môi không tổn hao và không gian tự do**
>
> Suy ra $\alpha, \beta, u, \lambda, \eta$ khi $\sigma = 0$ (điện môi không tổn hao) và trong không gian tự do ($\varepsilon = \varepsilon_0, \mu = \mu_0$).

> **Answer #1: Điện môi không tổn hao và không gian tự do**
>
> **Điện môi không tổn hao** ($\sigma \approx 0$, $\varepsilon = \varepsilon_0\varepsilon_r$, $\mu = \mu_0\mu_r$):
>
> $$\alpha = 0, \qquad \beta = \omega\sqrt{\mu\varepsilon}, \qquad u = \frac{1}{\sqrt{\mu\varepsilon}}, \qquad \lambda = \frac{2\pi}{\beta}, \qquad \eta = \sqrt{\frac{\mu}{\varepsilon}}\angle 0^\circ$$
>
> $\mathbf{E}$ và $\mathbf{H}$ đồng pha ($\theta_\eta = 0$).
>
> **Không gian tự do** ($\sigma = 0, \varepsilon = \varepsilon_0, \mu = \mu_0$):
>
> $$\alpha = 0, \qquad \beta = \omega\sqrt{\mu_0\varepsilon_0} = \frac{\omega}{c}, \qquad u = c = \frac{1}{\sqrt{\mu_0\varepsilon_0}} \approx 3\times 10^8\ \text{m/s}$$
>
> $$\eta_0 = \sqrt{\frac{\mu_0}{\varepsilon_0}} = 120\pi \approx 377\ \Omega$$

> **Question #2: Quy tắc hướng của sóng phẳng ngang (TEM)**
>
> Viết hệ thức giữa ba vectơ đơn vị $\mathbf{a}_k$ (phương truyền), $\mathbf{a}_E$ (hướng $\mathbf{E}$) và $\mathbf{a}_H$ (hướng $\mathbf{H}$).

> **Answer #2: Quy tắc hướng của sóng phẳng ngang (TEM)**
>
> Sóng phẳng đều là sóng điện từ ngang (TEM): $\mathbf{E} \perp \mathbf{H}$, $\mathbf{E} \perp \mathbf{a}_k$, $\mathbf{H} \perp \mathbf{a}_k$, tạo thành tam diện thuận:
>
> $$\mathbf{a}_k \times \mathbf{a}_E = \mathbf{a}_H, \qquad \mathbf{a}_k \times \mathbf{a}_H = -\mathbf{a}_E, \qquad \mathbf{a}_E \times \mathbf{a}_H = \mathbf{a}_k$$
>
> Nhớ nhanh: quay từ $\mathbf{E}$ sang $\mathbf{H}$ theo quy tắc bàn tay phải cho chiều truyền $\mathbf{a}_k$.

> **Question #3: Sóng phẳng trong chất dẫn điện tốt ($\sigma \gg \omega\varepsilon$)**
>
> Viết các công thức xấp xỉ cho $\alpha, \beta, u, \lambda, \eta$ và biểu thức trường $\mathbf{E}, \mathbf{H}$ trong chất dẫn tốt.

> **Answer #3: Sóng phẳng trong chất dẫn điện tốt ($\sigma \gg \omega\varepsilon$)**
>
> Khi $\dfrac{\sigma}{\omega\varepsilon} \gg 1$ ($\sigma \approx \infty, \varepsilon = \varepsilon_0, \mu = \mu_0\mu_r$):
>
> $$\alpha = \beta = \sqrt{\frac{\omega\mu\sigma}{2}} = \sqrt{\pi f \mu \sigma}$$
>
> $$u = \frac{\omega}{\beta} = \sqrt{\frac{2\omega}{\mu\sigma}}, \qquad \lambda = \frac{2\pi}{\beta} = 2\pi\delta$$
>
> $$\eta = \sqrt{\frac{\omega\mu}{\sigma}}\angle 45^\circ = \frac{1 + j}{\sigma\delta}$$
>
> Với sóng truyền theo $+z$: $\mathbf{E} = E_0 e^{-\alpha z}\cos(\omega t - \beta z)\,\mathbf{a}_x$ và $\mathbf{H} = \dfrac{E_0}{\sqrt{\omega\mu/\sigma}} e^{-\alpha z}\cos(\omega t - \beta z - 45^\circ)\,\mathbf{a}_y$ ($\mathbf{E}$ sớm pha hơn $\mathbf{H}$ đúng $45^\circ$).
>
> *Lưu ý*: Phần Summary trang 463 của Sadiku ghi nhầm $\sigma/(\omega\varepsilon) \to 0$ cho chất dẫn tốt; điều kiện đúng là $\sigma/(\omega\varepsilon) \to \infty$.

> **Question #4: Độ sâu xuyên thấu $\delta$, điện trở mặt $R_s$ và điện trở xoay chiều $R_{ac}$**
>
> Định nghĩa $\delta$, viết $R_s$ và $R_{ac}$ cho dải dẫn rộng $w$ dài $\ell$, cùng tỉ số $R_{ac}/R_{dc}$ cho dây dẫn tròn bán kính $a$.

> **Answer #4: Độ sâu xuyên thấu $\delta$, điện trở mặt $R_s$ và điện trở xoay chiều $R_{ac}$**
>
> Độ sâu xuyên thấu (khoảng cách để biên độ trường giảm còn $e^{-1} \approx 36.8\%$):
>
> $$\delta = \frac{1}{\alpha} \quad (\text{tổng quát}), \qquad \delta = \frac{1}{\sqrt{\pi f \mu \sigma}} \quad (\text{chất dẫn tốt})$$
>
> Khi đó $\mathbf{E}(z,t) = E_0 e^{-z/\delta}\cos(\omega t - z/\delta)\,\mathbf{a}_x$. Với đồng ($\sigma = 5.8\times 10^7$ S/m, $\mu = \mu_0$): $\delta \approx \dfrac{66.1}{\sqrt{f}}\ \text{mm}$.
>
> Do hiệu ứng bề mặt (skin effect), dòng xoay chiều tần số cao tập trung chủ yếu trong lớp vỏ dày $\delta$:
>
> $$R_s = \frac{1}{\sigma\delta} = \sqrt{\frac{\pi f \mu}{\sigma}}\ (\Omega/\text{sq})$$
>
> $$R_{ac} = \frac{\ell}{\sigma\delta w} = \frac{R_s\,\ell}{w}$$
>
> So với điện trở một chiều $R_{dc} = \dfrac{\ell}{\sigma S}$: với dây dẫn tròn bán kính $a$ ($\delta \ll a$, chu vi $w = 2\pi a$, tiết diện $S = \pi a^2$):
>
> $$\frac{R_{ac}}{R_{dc}} = \frac{\pi a^2}{2\pi a\,\delta} = \frac{a}{2\delta}$$

> **Question #5: Bảng so sánh nhanh 4 loại môi trường**
>
> Tóm tắt $\alpha, \beta, |\eta|, \theta_\eta$ cho 4 loại môi trường chính của Chương 10.

> **Answer #5: Bảng so sánh nhanh 4 loại môi trường**
>
> | Môi trường | Điều kiện | $\alpha$ | $\beta$ | $|\eta|$ | $\theta_\eta$ |
> |---|---|---|---|---|---|
> | Không gian tự do | $\sigma=0, \varepsilon_0, \mu_0$ | $0$ | $\omega/c$ | $120\pi \approx 377\ \Omega$ | $0^\circ$ |
> | Điện môi không tổn hao | $\sigma \ll \omega\varepsilon$ | $0$ | $\omega\sqrt{\mu\varepsilon}$ | $\sqrt{\mu/\varepsilon}$ | $0^\circ$ |
> | Điện môi có tổn hao | $\sigma \ne 0$ | $\omega\sqrt{\frac{\mu\varepsilon}{2}(\sqrt{1+\tan^2\theta}-1)}$ | $\omega\sqrt{\frac{\mu\varepsilon}{2}(\sqrt{1+\tan^2\theta}+1)}$ | $\frac{\sqrt{\mu/\varepsilon}}{(1+\tan^2\theta)^{1/4}}$ | $\frac{1}{2}\arctan\frac{\sigma}{\omega\varepsilon}$ |
> | Chất dẫn điện tốt | $\sigma \gg \omega\varepsilon$ | $\sqrt{\pi f\mu\sigma}$ | $\sqrt{\pi f\mu\sigma}$ | $\sqrt{\omega\mu/\sigma}$ | $45^\circ$ |


### Bài 10.4: Công suất và vectơ Poynting

#### Đề bài

Trình bày công thức: định lý Poynting, vectơ Poynting tức thời, mật độ công suất trung bình theo thời gian $\mathbf{P}_{ave}$ và công suất tổng truyền qua mặt $S$ (Mục 10.7, trang 435–438).

> **Question #1: Định lý Poynting và ý nghĩa từng số hạng**
>
> Viết dạng tích phân của định lý Poynting và giải thích ý nghĩa vật lý của từng số hạng.

> **Answer #1: Định lý Poynting và ý nghĩa từng số hạng**
>
> $$\oint_S (\mathbf{E}\times\mathbf{H})\cdot d\mathbf{S} = -\frac{\partial}{\partial t}\int_v \left(\frac{1}{2}\varepsilon E^2 + \frac{1}{2}\mu H^2\right) dv - \int_v \sigma E^2\,dv$$
>
> - Vế trái: tổng công suất tức thời **ra khỏi** thể tích $v$ qua mặt kín $S$, với vectơ Poynting tức thời $\mathbf{P} = \mathbf{E}\times\mathbf{H}$ (W/m$^2$).
> - Số hạng 1 vế phải: tốc độ **giảm** năng lượng điện từ tích trữ (điện trường $\frac{1}{2}\varepsilon E^2$ và từ trường $\frac{1}{2}\mu H^2$) trong thể tích $v$.
> - Số hạng 2 vế phải: công suất **tiêu tán nhiệt** (tổn hao Ohmic) trong thể tích $v$.

> **Question #2: Vectơ Poynting tức thời và trung bình theo thời gian**
>
> Viết $\mathbf{P}(z,t)$ và $\mathbf{P}_{ave}$ (cả dạng phasor lẫn dạng tường minh theo $E_0, |\eta|, \theta_\eta, \alpha$) cho sóng phẳng truyền theo $+z$.

> **Answer #2: Vectơ Poynting tức thời và trung bình theo thời gian**
>
> Vectơ Poynting tức thời:
>
> $$\mathbf{P}(z,t) = \frac{E_0^2}{2|\eta|} e^{-2\alpha z}\left[\cos\theta_\eta + \cos(2\omega t - 2\beta z - \theta_\eta)\right]\mathbf{a}_z$$
>
> Mật độ công suất trung bình theo thời gian (vì $\cos(2\omega t + \dots)$ có trung bình bằng 0):
>
> $$\mathbf{P}_{ave} = \frac{1}{T}\int_0^T \mathbf{P}(z,t)\,dt = \frac{1}{2}\operatorname{Re}\left(\mathbf{E}_s \times \mathbf{H}_s^*\right)$$
>
> $$\mathbf{P}_{ave} = \frac{E_0^2}{2|\eta|} e^{-2\alpha z}\cos\theta_\eta\,\mathbf{a}_z = \frac{1}{2}|\eta| H_0^2 e^{-2\alpha z}\cos\theta_\eta\,\mathbf{a}_z$$
>
> Tổng công suất trung bình qua mặt $S$ (pháp tuyến đơn vị $\mathbf{a}_n$):
>
> $$P_{ave} = \int_S \mathbf{P}_{ave}\cdot d\mathbf{S}$$
>
> Với sóng phẳng đều đi qua mặt phẳng diện tích $S$: $P_{ave} = (\mathbf{P}_{ave}\cdot\mathbf{a}_n)\,S$. Chú ý hệ số suy hao công suất là $e^{-2\alpha z}$ (gấp đôi $\alpha$ của biên độ trường).


### Bài 10.5: Phản xạ và truyền qua của sóng phẳng tới vuông góc

#### Đề bài

Trình bày công thức: sóng tới, sóng phản xạ, sóng truyền qua tại mặt phân cách $z = 0$; hệ số phản xạ $\Gamma$, hệ số truyền qua $\tau$; sóng đứng trước mặt dẫn điện lý tưởng và tỉ số sóng đứng $s$ (SWR) (Mục 10.8, trang 440–445).

> **Question #1: Hệ số phản xạ $\Gamma$ và hệ số truyền qua $\tau$**
>
> Với mặt phân cách phẳng $z = 0$ giữa môi trường 1 ($z < 0$, $\eta_1$) và môi trường 2 ($z > 0$, $\eta_2$), viết biểu thức trường và công thức $\Gamma$, $\tau$ theo $\eta_1, \eta_2$.

> **Answer #1: Hệ số phản xạ $\Gamma$ và hệ số truyền qua $\tau$**
>
> Các thành phần trường dạng phasor:
>
> $$\mathbf{E}_{is} = E_{i0} e^{-\gamma_1 z}\mathbf{a}_x, \qquad \mathbf{H}_{is} = \frac{E_{i0}}{\eta_1} e^{-\gamma_1 z}\mathbf{a}_y$$
>
> $$\mathbf{E}_{rs} = E_{r0} e^{\gamma_1 z}\mathbf{a}_x, \qquad \mathbf{H}_{rs} = -\frac{E_{r0}}{\eta_1} e^{\gamma_1 z}\mathbf{a}_y$$
>
> $$\mathbf{E}_{ts} = E_{t0} e^{-\gamma_2 z}\mathbf{a}_x, \qquad \mathbf{H}_{ts} = \frac{E_{t0}}{\eta_2} e^{-\gamma_2 z}\mathbf{a}_y$$
>
> Áp dụng điều kiện biên liên tục $E_t$ và $H_t$ tại $z = 0$ ($E_{i0} + E_{r0} = E_{t0}$ và $(E_{i0} - E_{r0})/\eta_1 = E_{t0}/\eta_2$):
>
> $$\Gamma = \frac{E_{r0}}{E_{i0}} = \frac{\eta_2 - \eta_1}{\eta_2 + \eta_1}, \qquad \tau = \frac{E_{t0}}{E_{i0}} = \frac{2\eta_2}{\eta_2 + \eta_1}$$
>
> Hệ thức liên hệ: $1 + \Gamma = \tau$ và $0 \le |\Gamma| \le 1$. Đối với biên độ từ trường: $\dfrac{H_{r0}}{H_{i0}} = -\Gamma$ và $\dfrac{H_{t0}}{H_{i0}} = \tau\dfrac{\eta_1}{\eta_2}$.

> **Question #2: Sóng đứng khi tới vuông góc mặt dẫn điện lý tưởng (PEC)**
>
> Cho môi trường 1 không tổn hao ($\sigma_1 = 0$) và môi trường 2 là PEC ($\sigma_2 = \infty, \eta_2 = 0$). Xác định $\Gamma, \tau$ và biểu thức sóng đứng $\mathbf{E}_1(z,t), \mathbf{H}_1(z,t)$.

> **Answer #2: Sóng đứng khi tới vuông góc mặt dẫn điện lý tưởng (PEC)**
>
> Vì $\eta_2 = 0$ nên $\Gamma = -1$, $\tau = 0$ (phản xạ toàn phần, không có sóng truyền vào PEC). Chồng chập sóng tới và sóng phản xạ trong vùng $z \le 0$:
>
> $$\mathbf{E}_1(z,t) = 2E_{i0}\sin(\beta_1 z)\sin(\omega t)\,\mathbf{a}_x$$
>
> $$\mathbf{H}_1(z,t) = \frac{2E_{i0}}{\eta_1}\cos(\beta_1 z)\cos(\omega t)\,\mathbf{a}_y$$
>
> Đây là sóng đứng thuần túy (nút điện trường tại $z = -n\lambda_1/2$, bụng điện trường tại $z = -(2n+1)\lambda_1/4$; nút và bụng của $\mathbf{H}_1$ đổi chỗ với $\mathbf{E}_1$). Công suất truyền trung bình bằng 0: $\mathbf{P}_{1,ave} = \mathbf{P}_{2,ave} = 0$.

> **Question #3: Vị trí cực đại/cực tiểu và tỉ số sóng đứng $s$ (SWR)**
>
> Trong trường hợp cả hai môi trường đều không tổn hao ($\sigma_1 = \sigma_2 = 0$), viết vị trí $|E_1|_{\max}, |E_1|_{\min}$ và công thức SWR $s$.

> **Answer #3: Vị trí cực đại/cực tiểu và tỉ số sóng đứng $s$ (SWR)**
>
> - Nếu $\eta_2 > \eta_1$ ($\Gamma > 0$): $|E_1|_{\max}$ tại $z_{\max} = -\dfrac{n\lambda_1}{2}$; $|E_1|_{\min}$ tại $z_{\min} = -\dfrac{(2n+1)\lambda_1}{4}$ ($n = 0, 1, 2, \dots$).
> - Nếu $\eta_2 < \eta_1$ ($\Gamma < 0$): hai vị trí đảo ngược lại ($|E_1|_{\max}$ tại $-(2n+1)\lambda_1/4$, $|E_1|_{\min}$ tại $-n\lambda_1/2$).
> - Cực đại của $|H_1|$ trùng cực tiểu của $|E_1|$ và ngược lại. Khoảng cách giữa hai cực đại (hoặc hai cực tiểu) liên tiếp là $\lambda_1/2$.
>
> Tỉ số sóng đứng (standing-wave ratio — SWR):
>
> $$s = \frac{|\mathbf{E}_1|_{\max}}{|\mathbf{E}_1|_{\min}} = \frac{|\mathbf{H}_1|_{\max}}{|\mathbf{H}_1|_{\min}} = \frac{1 + |\Gamma|}{1 - |\Gamma|}, \qquad |\Gamma| = \frac{s - 1}{s + 1}$$
>
> Đổi sang dB: $s\ (\text{dB}) = 20\log_{10} s$. Ta luôn có $1 \le s < \infty$ (và $s = 1$ khi phối hợp hoàn toàn $\Gamma = 0$, $s = \infty$ khi phản xạ toàn phần $|\Gamma| = 1$).


### Bài 10.6: Sóng phẳng tới xiên góc và công thức Fresnel

#### Đề bài

Trình bày công thức: biểu diễn sóng phẳng xiên góc theo vectơ sóng $\mathbf{k}$, định luật phản xạ, định luật Snell, hệ số Fresnel ($\Gamma, \tau$) và góc Brewster cho phân cực song song ($\parallel$) và phân cực vuông góc ($\perp$) (Mục 10.9, trang 451–457).

> **Question #1: Biểu diễn sóng phẳng xiên góc theo vectơ sóng $\mathbf{k}$**
>
> Viết $\mathbf{E}(\mathbf{r}, t)$, phương trình tán sắc của $\mathbf{k}$ và công thức suy ra $\mathbf{H}$ từ $\mathbf{E}$ và $\mathbf{k}$.

> **Answer #1: Biểu diễn sóng phẳng xiên góc theo vectơ sóng $\mathbf{k}$**
>
> Sóng truyền theo hướng $\mathbf{k}$:
>
> $$\mathbf{E}(\mathbf{r}, t) = \mathbf{E}_0\cos(\mathbf{k}\cdot\mathbf{r} - \omega t) = \operatorname{Re}\left(\mathbf{E}_0 e^{j(\mathbf{k}\cdot\mathbf{r} - \omega t)}\right)$$
>
> hay tương đương với quy ước phasor $e^{j\omega t}$: $\mathbf{E}_s(\mathbf{r}) = \mathbf{E}_0 e^{-j\mathbf{k}\cdot\mathbf{r}}$ (nếu số mũ là $+j\mathbf{k}\cdot\mathbf{r}$ thì sóng truyền theo hướng **$-\mathbf{k}$**).
>
> Độ lớn vectơ sóng:
>
> $$k = |\mathbf{k}| = \sqrt{k_x^2 + k_y^2 + k_z^2} = \omega\sqrt{\mu\varepsilon} = \frac{\omega}{u}$$
>
> Các quan hệ từ phương trình Maxwell:
>
> $$\mathbf{k}\cdot\mathbf{E} = 0, \qquad \mathbf{k}\cdot\mathbf{H} = 0, \qquad \mathbf{H} = \frac{1}{\omega\mu}\,\mathbf{k}\times\mathbf{E} = \frac{\mathbf{a}_k \times \mathbf{E}}{\eta}$$

> **Question #2: Định luật phản xạ và định luật Snell**
>
> Từ điều kiện phối hợp pha tại mặt phân cách $z = 0$ ($\omega_i = \omega_r = \omega_t$, $k_{ix} = k_{rx} = k_{tx}$), viết định luật phản xạ và định luật khúc xạ Snell.

> **Answer #2: Định luật phản xạ và định luật Snell**
>
> - Định luật phản xạ: $\theta_r = \theta_i$.
> - Định luật Snell:
>
> $$\frac{\sin\theta_t}{\sin\theta_i} = \frac{k_i}{k_t} = \frac{u_2}{u_1} = \sqrt{\frac{\mu_1\varepsilon_1}{\mu_2\varepsilon_2}} \iff n_1\sin\theta_i = n_2\sin\theta_t$$
>
> với chiết suất $n = c\sqrt{\mu\varepsilon} = \dfrac{c}{u}$ (với môi trường không từ tính $\mu = \mu_0$: $n = \sqrt{\varepsilon_r}$), và:
>
> $$\cos\theta_t = \sqrt{1 - \left(\frac{u_2}{u_1}\right)^2\sin^2\theta_i}$$
>
> *Lưu ý*: Phương trình (10.103) trang 453 của Sadiku in nhầm $\mu_2/\mu_1$ thay vì $u_2/u_1$ ở biểu thức giữa.

> **Question #3: Hệ số Fresnel cho phân cực song song ($\parallel$, TM)**
>
> Khi vectơ $\mathbf{E}$ nằm **trong** mặt phẳng tới (chứa $\mathbf{k}_i$ và pháp tuyến mặt phân cách), viết $\Gamma_\parallel$, $\tau_\parallel$ và hệ thức liên hệ giữa chúng.

> **Answer #3: Hệ số Fresnel cho phân cực song song ($\parallel$, TM)**
>
> $$\Gamma_\parallel = \frac{\eta_2\cos\theta_t - \eta_1\cos\theta_i}{\eta_2\cos\theta_t + \eta_1\cos\theta_i}, \qquad \tau_\parallel = \frac{2\eta_2\cos\theta_i}{\eta_2\cos\theta_t + \eta_1\cos\theta_i}$$
>
> Hệ thức liên hệ:
>
> $$1 + \Gamma_\parallel = \tau_\parallel\frac{\cos\theta_t}{\cos\theta_i}$$
>
> (Khác với tới vuông góc và phân cực vuông góc ở thừa số $\cos\theta_t/\cos\theta_i$.)

> **Question #4: Hệ số Fresnel cho phân cực vuông góc ($\perp$, TE)**
>
> Khi vectơ $\mathbf{E}$ **vuông góc** với mặt phẳng tới, viết $\Gamma_\perp$, $\tau_\perp$ và hệ thức liên hệ.

> **Answer #4: Hệ số Fresnel cho phân cực vuông góc ($\perp$, TE)**
>
> $$\Gamma_\perp = \frac{\eta_2\cos\theta_i - \eta_1\cos\theta_t}{\eta_2\cos\theta_i + \eta_1\cos\theta_t}, \qquad \tau_\perp = \frac{2\eta_2\cos\theta_i}{\eta_2\cos\theta_i + \eta_1\cos\theta_t}$$
>
> Hệ thức liên hệ:
>
> $$1 + \Gamma_\perp = \tau_\perp$$
>
> Khi $\theta_i = \theta_t = 0^\circ$ (tới vuông góc), $\Gamma_\perp = \Gamma = (\eta_2 - \eta_1)/(\eta_2 + \eta_1)$ và $\Gamma_\parallel = -\Gamma$ (do quy ước chiều dương của $\mathbf{E}_r$).

> **Question #5: Góc Brewster (góc phân cực) cho hai loại phân cực**
>
> Định nghĩa góc Brewster $\theta_B$ ($\Gamma = 0$, không có sóng phản xạ) và viết công thức tổng quát lẫn trường hợp không từ tính ($\mu_1 = \mu_2 = \mu_0$).

> **Answer #5: Góc Brewster (góc phân cực) cho hai loại phân cực**
>
> **Phân cực song song ($\parallel$):**
>
> $$\sin^2\theta_{B\parallel} = \frac{1 - \dfrac{\mu_2\varepsilon_1}{\mu_1\varepsilon_2}}{1 - \left(\dfrac{\varepsilon_1}{\varepsilon_2}\right)^2}$$
>
> Trường hợp không từ tính ($\mu_1 = \mu_2 = \mu_0$):
>
> $$\sin\theta_{B\parallel} = \sqrt{\frac{\varepsilon_2}{\varepsilon_1 + \varepsilon_2}}, \qquad \tan\theta_{B\parallel} = \sqrt{\frac{\varepsilon_2}{\varepsilon_1}} = \frac{n_2}{n_1}$$
>
> **Phân cực vuông góc ($\perp$):**
>
> $$\sin^2\theta_{B\perp} = \frac{1 - \dfrac{\mu_1\varepsilon_2}{\mu_2\varepsilon_1}}{1 - \left(\dfrac{\mu_1}{\mu_2}\right)^2}$$
>
> - Nếu $\mu_1 = \mu_2$ (môi trường không từ tính): **không tồn tại** góc Brewster cho phân cực vuông góc.
> - Nếu $\varepsilon_1 = \varepsilon_2$ và $\mu_1 \ne \mu_2$: $\tan\theta_{B\perp} = \sqrt{\mu_2/\mu_1}$.
