# Trường điện từ

## Chương 12: Ống dẫn sóng (Waveguides) — Trình bày công thức


### Bài 12.16: Phương trình Helmholtz và nghiệm tổng quát trong ống dẫn sóng

#### Đề bài

Trình bày công thức: hệ phương trình Maxwell cho ống dẫn sóng, phương trình Helmholtz cho các thành phần dọc $E_z$, $H_z$ và dạng nghiệm tổng quát trong ống chữ nhật.

> **Question #1: Vì sao chỉ cần giải hai thành phần dọc $E_z$ và $H_z$?**
>
> Trình bày ý tưởng tách trường thành phần ngang và phần dọc, và cách thu được các thành phần ngang từ $E_z$, $H_z$.

> **Answer #1: Vì sao chỉ cần giải hai thành phần dọc $E_z$ và $H_z$?**
>
> Giả sử sóng truyền theo $+z$ với thừa số $e^{-j\beta z}$ và ống dẫn là vô hạn theo $z$. Đặt $E_z = E_{zs}(x,y)e^{-j\beta z}$, $H_z = H_{zs}(x,y)e^{-j\beta z}$. Từ $\nabla\times\mathbf{E} = -j\omega\mu\mathbf{H}$ và $\nabla\times\mathbf{H} = j\omega\varepsilon\mathbf{E}$, bốn thành phần ngang biểu diễn được hoàn toàn qua hai thành phần dọc:
>
> $$H_{xs} = -\frac{j}{k_c^2}\left(\beta\frac{\partial H_{zs}}{\partial x} - \omega\varepsilon\frac{\partial E_{zs}}{\partial y}\right), \qquad H_{ys} = -\frac{j}{k_c^2}\left(\beta\frac{\partial H_{zs}}{\partial y} + \omega\varepsilon\frac{\partial E_{zs}}{\partial x}\right)$$
>
> $$E_{xs} = -\frac{j}{k_c^2}\left(\beta\frac{\partial E_{zs}}{\partial x} + \omega\mu\frac{\partial H_{zs}}{\partial y}\right), \qquad E_{ys} = -\frac{j}{k_c^2}\left(\beta\frac{\partial E_{zs}}{\partial y} - \omega\mu\frac{\partial H_{zs}}{\partial x}\right)$$
>
> với $k_c^2 = k^2 - \beta^2 = \left(\dfrac{m\pi}{a}\right)^2 + \left(\dfrac{n\pi}{b}\right)^2$ và $k = \omega\sqrt{\mu\varepsilon}$.
>
> Như vậy chỉ cần tìm $E_{zs}$, $H_{zs}$; phần còn lại suy ra bằng đạo hàm.

> **Question #2: Phương trình Helmholtz và nghiệm trong ống chữ nhật**
>
> Viết phương trình cho $E_{zs}$, $H_{zs}$ và nghiệm thỏa điều kiện biên trên bốn thành dẫn.

> **Answer #2: Phương trình Helmholtz và nghiệm trong ống chữ nhật**
>
> $$\left(\frac{\partial^2}{\partial x^2} + \frac{\partial^2}{\partial y^2} + k_c^2\right)E_{zs} = 0, \qquad \left(\frac{\partial^2}{\partial x^2} + \frac{\partial^2}{\partial y^2} + k_c^2\right)H_{zs} = 0$$
>
> Điều kiện biên trên thành dẫn lý tưởng ($x = 0, a$ và $y = 0, b$): $E_z = 0$ (thành tiếp tuyến với $E_z$) và $\partial H_z/\partial n = 0$.
>
> Nghiệm tách biến cho hai họ mode:
>
> $$E_{zs} = E_0\sin\frac{m\pi x}{a}\sin\frac{n\pi y}{b}\,e^{-j\beta z}\quad (\text{TM},\ m,n \ge 1)$$
>
> $$H_{zs} = H_0\cos\frac{m\pi x}{a}\cos\frac{n\pi y}{b}\,e^{-j\beta z}\quad (\text{TE},\ m,n \ge 0,\ \text{không đồng thời bằng } 0)$$
>
> Từ đây $k_c^2 = \left(\dfrac{m\pi}{a}\right)^2 + \left(\dfrac{n\pi}{b}\right)^2$ chính là trị riêng của bài toán.


### Bài 12.17: Tần số cắt, bước sóng cắt và hằng số pha

#### Đề bài

Trình bày công thức: tần số cắt, bước sóng cắt, hằng số pha và điều kiện lan truyền của mode $_{mn}$.

> **Question #3: Tần số cắt và bước sóng cắt**
>
> Viết $f_{cmn}$ và $\lambda_{cmn}$ theo kích thước ống và môi trường.

> **Answer #3: Tần số cắt và bước sóng cắt**
>
> Tần số cắt là tần số mà tại đó $\beta = 0$ (tức $k_c = k$):
>
> $$f_{cmn} = \frac{u'}{2}\sqrt{\left(\frac{m}{a}\right)^2 + \left(\frac{n}{b}\right)^2}, \qquad \lambda_{cmn} = \frac{u'}{f_{cmn}} = \frac{2}{\sqrt{(m/a)^2 + (n/b)^2}}$$
>
> với $u' = \dfrac{1}{\sqrt{\mu\varepsilon}}$ là vận tốc ánh sáng trong môi trường ruột ống.
>
> Mode chỉ **lan truyền** khi $f > f_{cmn}$; khi $f < f_{cmn}$ mode bị **suy giảm** (evanescent).

> **Question #4: Hằng số pha $\beta$ và hằng số truyền $\gamma$**
>
> Viết $\beta$ theo $k$, $k_c$ và $f_c/f$, và nêu dạng của $\gamma$ trong hai miền tần số.

> **Answer #4: Hằng số pha $\beta$ và hằng số truyền $\gamma$**
>
> $$\beta = \frac{2\pi}{\lambda} = \sqrt{k^2 - k_c^2} = k\sqrt{1 - \left(\frac{f_c}{f}\right)^2}, \qquad k = \omega\sqrt{\mu\varepsilon} = \frac{\omega}{u'}$$
>
> $$\gamma = \sqrt{k_c^2 - k^2} = \alpha + j\beta$$
>
> - Khi $f > f_c$: $\beta$ thực, $\alpha = 0$, $\gamma = j\beta$ — sóng lan truyền không suy hao (nếu thành dẫn lý tưởng và điện môi không tổn hao).
> - Khi $f < f_c$: $\beta = 0$ ảo, $\gamma = \alpha$ thực — sóng tắt theo hàm mũ $e^{-\alpha z}$.

> **Question #5: Mode trội (dominant mode) của ống chữ nhật**
>
> Mode nào có tần số cắt thấp nhất, và vì sao nó được dùng trong thực tế?

> **Answer #5: Mode trội (dominant mode) của ống chữ nhật**
>
> Với $a > b$, mode có tần số cắt nhỏ nhất là **TE$_{10}$**:
>
> $$f_{c10} = \frac{u'}{2a}, \qquad \lambda_{c10} = 2a$$
>
> TE$_{10}$ là mode trội vì dải tần đơn mode rộng nhất ($f_{c10} < f < f_{c20} = u'/a$, tức một quãng một octave), cấu trúc trường đơn giản (chỉ $E_y$, $H_x$, $H_z$) và dễ kích thích bằng probe. Mode TM thấp nhất là TM$_{11}$ với $f_{c11} = \dfrac{u'}{2}\sqrt{1/a^2 + 1/b^2}$.


### Bài 12.18: Bảng thành phần trường của mode TM và TE

#### Đề bài

Trình bày công thức: bảng thành phần trường của mode TM$_{mn}$ và TE$_{mn}$ trong ống chữ nhật (Bảng 12.1, trang 555).

> **Question #6: Các thành phần trường của mode TM$_{mn}$**
>
> Viết đầy đủ $E_{xs}$, $E_{ys}$, $E_{zs}$, $H_{xs}$, $H_{ys}$, $H_{zs}$ cho mode TM.

> **Answer #6: Các thành phần trường của mode TM$_{mn}$**
>
> Với $E_{zs} = E_0\sin\dfrac{m\pi x}{a}\sin\dfrac{n\pi y}{b}e^{-j\beta z}$:
>
> $$E_{xs} = -\frac{j\beta}{k_c^2}\frac{m\pi}{a}E_0\cos\frac{m\pi x}{a}\sin\frac{n\pi y}{b}\,e^{-j\beta z}$$
>
> $$E_{ys} = -\frac{j\beta}{k_c^2}\frac{n\pi}{b}E_0\sin\frac{m\pi x}{a}\cos\frac{n\pi y}{b}\,e^{-j\beta z}$$
>
> $$H_{xs} = \frac{j\omega\varepsilon}{k_c^2}\frac{n\pi}{b}E_0\sin\frac{m\pi x}{a}\cos\frac{n\pi y}{b}\,e^{-j\beta z}$$
>
> $$H_{ys} = -\frac{j\omega\varepsilon}{k_c^2}\frac{m\pi}{a}E_0\cos\frac{m\pi x}{a}\sin\frac{n\pi y}{b}\,e^{-j\beta z}$$
>
> $$H_{zs} = 0, \qquad E_{zs}\ \text{như trên}$$
>
> Chỉ số hợp lệ: $m \ge 1$, $n \ge 1$.

> **Question #7: Các thành phần trường của mode TE$_{mn}$**
>
> Viết đầy đủ sáu thành phần cho mode TE.

> **Answer #7: Các thành phần trường của mode TE$_{mn}$**
>
> Với $H_{zs} = H_0\cos\dfrac{m\pi x}{a}\cos\dfrac{n\pi y}{b}e^{-j\beta z}$:
>
> $$E_{xs} = \frac{j\omega\mu}{k_c^2}\frac{n\pi}{b}H_0\cos\frac{m\pi x}{a}\sin\frac{n\pi y}{b}\,e^{-j\beta z}$$
>
> $$E_{ys} = -\frac{j\omega\mu}{k_c^2}\frac{m\pi}{a}H_0\sin\frac{m\pi x}{a}\cos\frac{n\pi y}{b}\,e^{-j\beta z}$$
>
> $$E_{zs} = 0$$
>
> $$H_{xs} = \frac{j\beta}{k_c^2}\frac{m\pi}{a}H_0\sin\frac{m\pi x}{a}\cos\frac{n\pi y}{b}\,e^{-j\beta z}$$
>
> $$H_{ys} = \frac{j\beta}{k_c^2}\frac{n\pi}{b}H_0\cos\frac{m\pi x}{a}\sin\frac{n\pi y}{b}\,e^{-j\beta z}$$
>
> $H_{zs}$ như trên. Dấu của $E_{xs}$, $E_{ys}$ được chọn để $\mathbf{E}\times\mathbf{H}$ hướng theo $+z$, tức $E_x/H_y = \eta$ và $E_y/H_x = -\eta$.
>
> Chỉ số hợp lệ: $m, n \ge 0$ nhưng không đồng thời bằng 0.

> **Question #8: Dạng rút gọn của mode TE$_{10}$**
>
> Viết các thành phần trường của mode trội TE$_{10}$ và nêu sự biến thiên theo $x$.

> **Answer #8: Dạng rút gọn của mode TE$_{10}$**
>
> Với $m = 1$, $n = 0$: $H_{zs} = H_0\cos\dfrac{\pi x}{a}e^{-j\beta z}$ và
>
> $$E_{ys} = -\frac{j\omega\mu a}{\pi}H_0\sin\frac{\pi x}{a}e^{-j\beta z}, \qquad H_{xs} = \frac{j\beta a}{\pi}H_0\sin\frac{\pi x}{a}e^{-j\beta z}$$
>
> $$E_{xs} = E_{zs} = H_{ys} = 0$$
>
> $E_y$ và $H_x$ biến thiên theo $\sin(\pi x/a)$: bằng 0 ở hai thành $x = 0$, $x = a$ và cực đại ở $x = a/2$. $H_z$ biến thiên theo $\cos(\pi x/a)$: cực đại ở hai thành và bằng 0 ở giữa. Sự biến thiên này được vẽ trong **Hình 12.7, trang 556**; đường sức trường tương ứng ở **Hình 12.8, trang 557**.


### Bài 12.19: Trở kháng sóng và vận tốc truyền

#### Đề bài

Trình bày công thức: trở kháng sóng $\eta$, vận tốc pha $u_p$, vận tốc nhóm $u_g$, bước sóng trong ống và góc nghiêng của mặt phẳng sóng.

> **Question #9: Trở kháng sóng của mode TM và TE**
>
> Viết $\eta$ cho hai họ mode và nêu giới hạn khi $f \to f_c$ và $f \to \infty$.

> **Answer #9: Trở kháng sóng của mode TM và TE**
>
> $$\eta' = \sqrt{\frac{\mu}{\varepsilon}}\ \ (\text{trở kháng nội của môi trường})$$
>
> $$\eta_{TM} = \frac{E_x}{H_y} = -\frac{E_y}{H_x} = \eta'\sqrt{1 - \left(\frac{f_c}{f}\right)^2}$$
>
> $$\eta_{TE} = \frac{E_x}{H_y} = -\frac{E_y}{H_x} = \frac{\eta'}{\sqrt{1 - \left(\frac{f_c}{f}\right)^2}}$$
>
> Nhận xét: $\eta_{TM} < \eta'$, $\eta_{TE} > \eta'$, và cả hai đều tiến tới $\eta'$ khi $f \gg f_c$. Khi $f \to f_c$: $\eta_{TM} \to 0$ và $\eta_{TE} \to \infty$. Đồ thị được vẽ trong **Hình 12.6, trang 555**.

> **Question #10: Vận tốc pha, vận tốc nhóm và hệ thức liên hệ**
>
> Viết $u_p$, $u_g$, $\lambda$ và chứng minh $u_p u_g = u'^2$.

> **Answer #10: Vận tốc pha, vận tốc nhóm và hệ thức liên hệ**
>
> $$u_p = \frac{\omega}{\beta} = \frac{u'}{\sqrt{1 - (f_c/f)^2}} > u', \qquad u_g = \frac{d\omega}{d\beta} = u'\sqrt{1 - \left(\frac{f_c}{f}\right)^2} < u'$$
>
> $$\lambda = \frac{2\pi}{\beta} = \frac{\lambda'}{\sqrt{1 - (f_c/f)^2}} = \frac{\lambda_0}{\sqrt{1 - (f_c/f)^2}},\qquad \lambda' = \frac{u'}{f}$$
>
> Nhân hai vế:
>
> $$u_p u_g = \frac{u'}{\sqrt{1-(f_c/f)^2}} \cdot u'\sqrt{1-\left(\frac{f_c}{f}\right)^2} = u'^2$$
>
> Ý nghĩa: chỉ $u_g$ là vận tốc truyền năng lượng/tín hiệu; $u_p$ có thể lớn hơn $u'$ nhưng không mang thông tin.

> **Question #11: Mô hình sóng phẳng nghiêng và góc $\theta$**
>
> Diễn giải sóng trong ống như hai sóng phẳng phản xạ qua lại; viết $\theta$, $u_p$, $u_g$ theo $\theta$.

> **Answer #11: Mô hình sóng phẳng nghiêng và góc $\theta$**
>
> Sóng trong ống tương đương hai sóng phẳng truyền chéo, phản xạ qua lại giữa hai thành, với $\theta$ là góc giữa phương truyền và trục $z$:
>
> $$\cos\theta = \frac{\beta}{k} = \sqrt{1 - \left(\frac{f_c}{f}\right)^2}$$
>
> $$u_p = \frac{u'}{\cos\theta}, \qquad u_g = u'\cos\theta, \qquad \lambda = \frac{\lambda'}{\cos\theta}$$
>
> Khi $f \to f_c$ thì $\theta \to 90^\circ$: sóng phẳng chạy ngang, không có thành phần dọc trục, $u_g \to 0$. Khi $f \gg f_c$ thì $\theta \to 0$: sóng chạy gần như thẳng theo trục. Minh họa ở **Hình 12.10, trang 564**.

> **Question #12: Sơ đồ phân vùng tần số theo mode**
>
> Trình bày cách đọc biểu đồ tần số cắt để xác định khoảng tần số làm việc đơn mode.

> **Answer #12: Sơ đồ phân vùng tần số theo mode**
>
> Vẽ các đường $f_{cmn}$ theo tỉ số $b/a$ (hoặc theo $a/\lambda$), mỗi mode là một đường; với một ống cụ thể, dựng đường thẳng đứng tại $a/b$ của ống rồi đọc các giao điểm. Miền nằm giữa $f_{c10}$ và tần số cắt gần nhất tiếp theo là **miền đơn mode**. Hình mẫu: **Hình 12.9, trang 559**.


### Bài 12.20: Công suất truyền và suy hao

#### Đề bài

Trình bày công thức: vector Poynting, công suất truyền qua tiết diện ống, công suất tiêu tán, và các thành phần suy hao $\alpha_c$, $\alpha_d$.

> **Question #13: Công suất truyền qua tiết diện ống**
>
> Viết biểu thức mật độ công suất trung bình và công suất tổng.

> **Answer #13: Công suất truyền qua tiết diện ống**
>
> $$\mathbf{P}_{ave} = \frac{1}{2}\operatorname{Re}\left(\mathbf{E}_s \times \mathbf{H}_s^*\right), \qquad P_{ave,z} = \frac{|E_{xs}|^2 + |E_{ys}|^2}{2\eta}$$
>
> $$P = \int_0^a\!\!\int_0^b P_{ave,z}\,dx\,dy = \frac{1}{2\eta}\int_0^a\!\!\int_0^b \left(|E_{xs}|^2 + |E_{ys}|^2\right)dx\,dy$$
>
> Với mode TE$_{10}$ kết quả rút gọn (tích phân $\sin^2$ cho $ab/2$, kết hợp với hệ số $1/2$ của trị trung bình thời gian thành $1/4$):
>
> $$P = \frac{|E_0|^2 ab}{4\eta_{TE}} = \frac{|H_0|^2 \eta_{TE}\, ab}{4}$$

> **Question #14: Công suất tiêu tán và hằng số suy hao tổng**
>
> Viết quy luật tắt dần của công suất theo $z$ và sự phân rã $\alpha = \alpha_c + \alpha_d$.

> **Answer #14: Công suất tiêu tán và hằng số suy hao tổng**
>
> $$P(z) = P_0 e^{-2\alpha z}, \qquad \alpha = \alpha_c + \alpha_d$$
>
> trong đó $\alpha_c$ là suy hao do dòng mặt trên thành dẫn hữu hạn, $\alpha_d$ là suy hao do điện môi có tổn hao. Công suất mất trên đoạn dài $L$:
>
> $$P_d = P_0\left(1 - e^{-2\alpha L}\right)$$
>
> Quy đổi đơn vị: suy hao theo dB bằng $8.686\,\alpha L$ (với $\alpha$ tính bằng Np/m).

> **Question #15: Suy hao điện môi $\alpha_d$**
>
> Viết $\alpha_d$ theo $\tan\delta$, $\eta'$ và $f_c/f$.

> **Answer #15: Suy hao điện môi $\alpha_d$**
>
> Với điện môi tổn hao nhỏ ($\sigma \ll \omega\varepsilon$), dùng $\tan\delta = \sigma/(\omega\varepsilon)$:
>
> $$\alpha_d = \frac{\sigma\eta'}{2\sqrt{1 - (f_c/f)^2}} = \frac{\omega\varepsilon\tan\delta\,\eta'}{2\sqrt{1-(f_c/f)^2}} = \frac{k\tan\delta}{2\sqrt{1-(f_c/f)^2}}$$
>
> Suy hao điện môi tăng theo tần số và tăng nhanh khi $f \to f_c$.

> **Question #16: Điện trở mặt và độ sâu xuyên thấu**
>
> Viết $R_s$, $\delta$ cho thành dẫn có độ dẫn $\sigma_c$.

> **Answer #16: Điện trở mặt và độ sâu xuyên thấu**
>
> $$\delta = \frac{1}{\sqrt{\pi f \mu \sigma_c}}, \qquad R_s = \frac{1}{\sigma_c \delta} = \sqrt{\frac{\pi f \mu}{\sigma_c}}$$
>
> $R_s$ là điện trở của một ô vuông màng dẫn dày $\delta$. Với đồng $\sigma_c = 5.8\times10^7$ S/m ở vài GHz, $\delta$ cỡ vài micromet.

> **Question #17: Suy hao dẫn $\alpha_c$ cho mode TE$_{10}$**
>
> Viết công thức $\alpha_c$ của mode trội và nêu cách tối ưu kích thước ống.

> **Answer #17: Suy hao dẫn $\alpha_c$ cho mode TE$_{10}$**
>
> $$\alpha_c = \frac{2R_s}{\eta' b}\sqrt{1 - \left(\frac{f_c}{f}\right)^2}\left[\frac{1}{2} + \frac{b}{a}\left(\frac{f_c}{f}\right)^2\right]$$
>
> hoặc dạng tương đương
>
> $$\alpha_c = \frac{R_s}{\eta' b}\cdot\frac{1 + \frac{2b}{a}(f_c/f)^2}{\sqrt{1-(f_c/f)^2}}$$
>
> Suy hao có cực tiểu theo $f$ và theo tỉ số $b/a$. Ống thực tế thường chọn $a \approx 2b$ và làm việc ở $f \approx 1.2$–$1.5 f_c$ để cân bằng giữa suy hao nhỏ và kích thước nhỏ.

> **Question #18: Suy hao dẫn $\alpha_c$ cho mode TE$_{mn}$ và TM$_{mn}$ tổng quát**
>
> Viết dạng tổng quát của $\alpha_c$.

> **Answer #18: Suy hao dẫn $\alpha_c$ cho mode TE$_{mn}$ và TM$_{mn}$ tổng quát**
>
> Dạng tổng quát (phương trình 12.69 và 12.70 của sách) gồm nhiều số hạng phụ thuộc $m$, $n$, $a$, $b$; cấu trúc chung cần nhớ là
>
> $$\alpha_c = \frac{R_s}{\eta' b}\cdot\frac{F\left(\frac{f_c}{f}, \frac{b}{a}, m, n\right)}{\sqrt{1-\left(\frac{f_c}{f}\right)^2}}$$
>
> với $F$ là một đa thức hữu tỉ của các tỉ số (đối với TE$_{10}$ thì $F = \frac{1}{2} + \frac{b}{a}\left(\frac{f_c}{f}\right)^2$ như ở Câu 17). Ba hệ quả cần nắm:
>
> - $\alpha_c \propto R_s/\eta'$: thành dẫn tốt hơn (hay $\eta'$ lớn hơn) thì suy hao nhỏ hơn.
> - $\alpha_c \propto 1/b$: ống lớn hơn thì suy hao nhỏ hơn, nhưng dễ bị đa mode.
> - Mẫu số $\sqrt{1-(f_c/f)^2}$ làm $\alpha_c \to \infty$ khi $f \to f_c$; vì vậy không bao giờ vận hành sát tần số cắt.


### Bài 12.21: Dòng mặt và đường sức trường trên thành ống

#### Đề bài

Trình bày công thức: dòng mặt $\mathbf{K}$ và mật độ điện tích mặt $\rho_s$ trên thành dẫn, và ý nghĩa của chúng.

> **Question #19: Công thức dòng mặt và điện tích mặt**
>
> Viết quan hệ giữa $\mathbf{K}$, $\rho_s$ với trường tại mặt dẫn.

> **Answer #19: Công thức dòng mặt và điện tích mặt**
>
> $$\mathbf{K} = \mathbf{a}_n \times \mathbf{H}, \qquad \rho_s = \mathbf{a}_n \cdot \mathbf{D} = \varepsilon\,\mathbf{a}_n\cdot\mathbf{E}$$
>
> với $\mathbf{a}_n$ là pháp tuyến đơn vị hướng ra khỏi vật dẫn. Vì $\mathbf{H}$ có thành phần tiếp tuyến khác 0 trên thành, $\mathbf{K}$ chạy dọc theo thành — chính là nguyên nhân gây tổn hao $R_s|\mathbf{K}|^2/2$ và do đó sinh ra $\alpha_c$. Hình minh họa dòng mặt: **Hình 12.11, trang 569**.

> **Question #20: Đường sức trường và tính trực giao**
>
> Viết phương trình độ dốc đường sức $E$ và $H$ và điều kiện trực giao.

> **Answer #20: Đường sức trường và tính trực giao**
>
> Trong mặt cắt $z = \text{const}$, đường sức thỏa
>
> $$\frac{dy}{dx}\bigg|_E = \frac{E_y}{E_x}, \qquad \frac{dy}{dx}\bigg|_H = \frac{H_y}{H_x}$$
>
> Với mode TM$_{mn}$:
>
> $$\frac{dy}{dx}\bigg|_E = \frac{na}{mb}\tan\frac{m\pi x}{a}\cot\frac{n\pi y}{b}, \qquad \frac{dy}{dx}\bigg|_H = -\frac{mb}{na}\cot\frac{m\pi x}{a}\tan\frac{n\pi y}{b}$$
>
> Tích hai hệ số góc bằng $-1$: hai họ đường sức trực giao nhau ở mọi điểm, phù hợp với $\mathbf{E}\perp\mathbf{H}$ và $\mathbf{E}\times\mathbf{H}$ hướng theo $+z$. Ví dụ hình vẽ: **Hình 12.13, trang 574** (TM$_{11}$) và **Hình 12.14, trang 575** (TE$_{11}$).


### Bài 12.22: Hốc cộng hưởng chữ nhật và hệ số phẩm chất

#### Đề bài

Trình bày công thức: tần số cộng hưởng, bước sóng cộng hưởng, điều kiện chỉ số mode, mode trội và hệ số phẩm chất $Q$ của hốc cộng hưởng chữ nhật.

> **Question #21: Tần số và bước sóng cộng hưởng**
>
> Viết $f_r$ và $\lambda_r$ theo $m$, $n$, $p$ và ba kích thước.

> **Answer #21: Tần số và bước sóng cộng hưởng**
>
> Hốc cộng hưởng là ống dẫn sóng bị "chốt" hai đầu bằng thành dẫn, tạo sóng đứng theo cả ba trục với $k_z = p\pi/c$:
>
> $$f_{rmnp} = \frac{u'}{2}\sqrt{\left(\frac{m}{a}\right)^2 + \left(\frac{n}{b}\right)^2 + \left(\frac{p}{c}\right)^2}$$
>
> $$\lambda_{rmnp} = \frac{2}{\sqrt{(m/a)^2 + (n/b)^2 + (p/c)^2}}$$
>
> Mỗi bộ $(m,n,p)$ cho một mode cộng hưởng rời rạc — hốc chỉ "cộng hưởng" ở các tần số này. Hình dạng hốc: **Hình 12.15, trang 576**.

> **Question #22: Điều kiện chỉ số và mode trội của hốc**
>
> Nêu ràng buộc $m$, $n$, $p$ cho mode TM và TE, và xác định mode trội.

> **Answer #22: Điều kiện chỉ số và mode trội của hốc**
>
> - TM$_{mnp}$: $E_z \ne 0$ cần $m \ge 1$, $n \ge 1$; $p \ge 0$ (kể cả $p = 0$). Mode TM thấp nhất là **TM$_{110}$** với $f_r = \dfrac{u'}{2}\sqrt{1/a^2 + 1/b^2}$.
> - TE$_{mnp}$: $H_z \ne 0$ cần $p \ge 1$; $m, n \ge 0$ nhưng không đồng thời bằng 0.
> - Mode trội là mode có $f_r$ nhỏ nhất. Khi $a > c$: so sánh $f_{101} = \frac{u'}{2}\sqrt{1/a^2 + 1/c^2}$ với $f_{110} = \frac{u'}{2}\sqrt{1/a^2 + 1/b^2}$; vì $b < c$ nên $f_{110} > f_{101}$, tức **TE$_{101}$ vẫn là mode trội**. Nói chung TE$_{101}$ là mode trội khi $c$ là cạnh dài nhất; nếu $b$ là cạnh dài nhất thì TE$_{011}$ mới là mode trội. Luôn tính $f_r$ cụ thể thay vì nhớ máy móc.
>
> Hốc rỗng có vô số mode cộng hưởng chồng lấn khi $f$ lớn; khoảng cách giữa các mode giảm dần nên phải chọn mode làm việc riêng.

> **Question #23: Hệ số phẩm chất $Q$ tổng quát**
>
> Viết định nghĩa $Q$ và công thức cho mode TE$_{101}$.

> **Answer #23: Hệ số phẩm chất $Q$ tổng quát**
>
> $$Q = \omega\frac{W}{P_L} = \omega\frac{\text{năng lượng trung bình tích trữ}}{\text{công suất tổn hao trung bình}}$$
>
> và độ rộng băng 3 dB liên hệ bởi $Q = \omega_r/\Delta\omega$. Với hốc đồng mode TE$_{101}$:
>
> $$Q_{TE101} = \frac{(a^2 + c^2)\,abc}{\delta\left[2b\left(a^3 + c^3\right) + ac\left(a^2 + c^2\right)\right]}, \qquad \delta = \frac{1}{\sqrt{\pi f_r \mu \sigma_c}}$$
>
> Vì $\delta \propto 1/\sqrt{f_r}$, $Q$ tăng theo $\sqrt{f_r}$ khi $f_r$ tăng; $Q$ càng cao thì hốc càng chọn lọc tần số tốt và tổn hao càng nhỏ.

> **Question #24: Quan hệ giữa ống dẫn sóng và hốc cộng hưởng**
>
> Có thể suy ra công thức hốc từ công thức ống dẫn sóng như thế nào?

> **Answer #24: Quan hệ giữa ống dẫn sóng và hốc cộng hưởng**
>
> Thay $\beta = p\pi/c$ (điều kiện sóng đứng theo trục $z$) vào hệ thức tán sắc của ống dẫn $\beta^2 = k^2 - k_c^2$:
>
> $$\left(\frac{p\pi}{c}\right)^2 = \omega_r^2\mu\varepsilon - \left(\frac{m\pi}{a}\right)^2 - \left(\frac{n\pi}{b}\right)^2$$
>
> Rút $\omega_r = 2\pi f_r$ được ngay công thức tần số cộng hưởng ở Câu 21. Tương tự, các công thức trường của hốc là công thức ống dẫn với $\beta$ thay bằng $p\pi/c$ và nhân thêm $\sin$ hoặc $\cos(p\pi z/c)$. Đây là cách nhớ nhanh toàn bộ chương: **ống dẫn = hốc mở hai đầu**, **hốc = ống dẫn bị chốt hai đầu**.
