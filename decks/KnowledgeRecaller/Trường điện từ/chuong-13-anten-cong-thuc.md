# Trường điện từ

## Chương 13: Anten (Antennas) — Trình bày công thức


### Bài 13.1: Quy trình tìm trường bức xạ và 4 anten cơ bản

#### Đề bài

Trình bày công thức: quy trình 4 bước xác định trường bức xạ từ thế vectơ từ trễ $\mathbf{A}$; trường vùng xa, công suất bức xạ $P_{\text{rad}}$, điện trở bức xạ $R_{\text{rad}}$ và trở kháng vào $Z_{in}$ của lưỡng cực Hertz, lưỡng cực $\lambda/2$, đơn cực $\lambda/4$ và vòng dây nhỏ (Mục 13.1–13.5, trang 588–601).

> **Question #1: Quy trình 4 bước tính trường bức xạ từ nguồn dòng**
>
> Nêu thứ tự các bước từ mật độ dòng $\mathbf{J}$ để suy ra $\mathbf{H}$, $\mathbf{E}$ và $P_{\text{rad}}$.

> **Answer #1: Quy trình 4 bước tính trường bức xạ từ nguồn dòng**
>
> 1. Tính thế vectơ từ trễ $\mathbf{A}$ (từ $\mathbf{J}$ hoặc dòng $I$).
> 2. Tính từ trường $\mathbf{H}$ từ $\mu\mathbf{H} = \nabla\times\mathbf{A}$.
> 3. Tính điện trường $\mathbf{E}$ từ $\nabla\times\mathbf{H} = j\omega\varepsilon\mathbf{E}$, hoặc ở **vùng xa** (môi trường không tổn hao): $\mathbf{E} = \eta\mathbf{H}\times\mathbf{a}_k$.
> 4. Tính công suất bức xạ trung bình: $\mathbf{P}_{ave} = \frac{1}{2}\operatorname{Re}(\mathbf{E}_s\times\mathbf{H}_s^*)$ và $P_{\text{rad}} = \oint_S \mathbf{P}_{ave}\cdot d\mathbf{S}$.
>
> Ở **vùng xa** (far-field), chỉ giữ lại các số hạng suy giảm theo $1/r$ (bỏ $1/r^2$ và $1/r^3$). Ranh giới vùng xa: $r_{\min} = \dfrac{2d^2}{\lambda}$, trong đó $d$ là kích thước lớn nhất của anten.

> **Question #2: Lưỡng cực Hertz (lưỡng cực ngắn $d\ell \le \lambda/10$)**
>
> Với dòng $I = I_0\cos\omega t$ chạy dọc trục $z$, viết trường vùng xa $H_{\phi s}, E_{\theta s}$, công suất bức xạ $P_{\text{rad}}$ và điện trở bức xạ $R_{\text{rad}}$.

> **Answer #2: Lưỡng cực Hertz (lưỡng cực ngắn $d\ell \le \lambda/10$)**
>
> Trường vùng xa ($\beta r \gg 1$):
>
> $$H_{\phi s} = \frac{j I_0 \beta\,d\ell}{4\pi r}\sin\theta\,e^{-j\beta r}, \qquad E_{\theta s} = \eta H_{\phi s}$$
>
> Công suất bức xạ và điện trở bức xạ (trong không gian tự do $\eta_0 = 120\pi\ \Omega$):
>
> $$P_{\text{rad}} = \frac{I_0^2 \pi \eta}{3}\left(\frac{d\ell}{\lambda}\right)^2 = 40\pi^2\left(\frac{d\ell}{\lambda}\right)^2 I_0^2 = \frac{1}{2}I_0^2 R_{\text{rad}}$$
>
> $$R_{\text{rad}} = \frac{2P_{\text{rad}}}{I_0^2} = 80\pi^2\left(\frac{d\ell}{\lambda}\right)^2\ (\Omega)$$
>
> Vì $d\ell/\lambda \ll 1$, $R_{\text{rad}}$ rất nhỏ nên lưỡng cực Hertz ít dùng trực tiếp trong thực tế.

> **Question #3: Lưỡng cực nửa bước sóng ($\lambda/2$) và đơn cực một phần tư bước sóng ($\lambda/4$)**
>
> Viết trường vùng xa, $P_{\text{rad}}$, $R_{\text{rad}}$ và $Z_{in}$ của lưỡng cực $\lambda/2$ và đơn cực $\lambda/4$ (trên mặt đất dẫn điện lý tưởng).

> **Answer #3: Lưỡng cực nửa bước sóng ($\lambda/2$) và đơn cực một phần tư bước sóng ($\lambda/4$)**
>
> **Lưỡng cực $\lambda/2$** (dòng $I_s = I_0\cos\beta z$, $-\lambda/4 \le z \le \lambda/4$):
>
> $$H_{\phi s} = \frac{j I_0 e^{-j\beta r}\cos\left(\frac{\pi}{2}\cos\theta\right)}{2\pi r\sin\theta}, \qquad E_{\theta s} = \eta H_{\phi s}$$
>
> $$P_{\text{rad}} \approx 36.56\,I_0^2, \qquad R_{\text{rad}} = 73\ \Omega, \qquad Z_{in} = 73 + j42.5\ \Omega$$
>
> (Đạt cộng hưởng thuần trở $X_{in} = 0$ khi rút ngắn nhẹ còn $\ell \approx 0.485\lambda$.)
>
> **Đơn cực $\lambda/4$** (trên mặt đất PEC vô hạn, chỉ bức xạ nửa không gian trên $0 \le \theta \le \pi/2$):
>
> - Trường phía trên mặt đất **giống hệt** lưỡng cực $\lambda/2$ với cùng $I_0$.
> - Công suất, điện trở bức xạ và trở kháng vào bằng **một nửa**:
>
> $$P_{\text{rad}} \approx 18.28\,I_0^2, \qquad R_{\text{rad}} = 36.5\ \Omega, \qquad Z_{in} = 36.5 + j21.25\ \Omega$$

> **Question #4: Anten vòng dây nhỏ (small loop, $N$ vòng)**
>
> Với vòng dây nằm trong mặt phẳng $xy$ có diện tích hiệu dụng $S = N\pi\rho_0^2$ (tròn) hoặc $S = Na^2$ (vuông), đường kính $d \le \lambda/10$, viết $E_{\phi s}, H_{\theta s}$ vùng xa và $R_{\text{rad}}$.

> **Answer #4: Anten vòng dây nhỏ (small loop, $N$ vòng)**
>
> Trường vùng xa:
>
> $$E_{\phi s} = \frac{120\pi^2 I_0 S}{r\lambda^2}\sin\theta\,e^{-j\beta r}, \qquad H_{\theta s} = -\frac{E_{\phi s}}{\eta}$$
>
> Điện trở bức xạ (trong không gian tự do):
>
> $$R_{\text{rad}} = \frac{320\pi^4 S^2}{\lambda^4} = 320\pi^6 N^2\left(\frac{\rho_0}{\lambda}\right)^4\ (\Omega)$$
>
> (Có thể tăng $R_{\text{rad}}$ đáng kể bằng cách tăng số vòng $N$, vì $R_{\text{rad}} \propto N^2$.)


### Bài 13.2: Các đặc trưng bức xạ của anten

#### Đề bài

Trình bày công thức: giản đồ bức xạ chuẩn hóa $f(\theta)$, cường độ bức xạ $U(\theta,\phi)$, độ tăng ích định hướng $G_d$, độ định hướng $D$, độ tăng ích công suất $G_p$ và hiệu suất bức xạ $\eta_r$ (Mục 13.6, trang 604–609).

> **Question #1: Giản đồ bức xạ và mặt phẳng E, H**
>
> Phân biệt giản đồ trường/công suất, mặt phẳng E và mặt phẳng H; minh họa cho lưỡng cực Hertz.

> **Answer #1: Giản đồ bức xạ và mặt phẳng E, H**
>
> - **Giản đồ trường** (field/voltage pattern): đồ thị cực của $f(\theta) = |E_s|/|E_s|_{\max}$.
> - **Giản đồ công suất** (power pattern): đồ thị cực của $f^2(\theta)$.
> - **Mặt phẳng E** (đứng): $\phi = \text{const}$, vẽ theo $\theta$ ($0 \le \theta \le \pi$).
> - **Mặt phẳng H** (ngang): $\theta = \pi/2$, vẽ theo $\phi$ ($0 \le \phi \le 2\pi$).
>
> Với lưỡng cực Hertz: $f(\theta) = |\sin\theta|$ (hình số 8 ở mặt phẳng E, hình tròn ở mặt phẳng H):
>
> > <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 360 195" width="360" height="195" role="img" aria-label="Giản đồ bức xạ lưỡng cực Hertz">
>   <g stroke="currentColor" fill="none" font-family="sans-serif">
>     <line x1="25" y1="95" x2="165" y2="95" stroke-width="0.7" stroke-opacity="0.4"/>
>     <line x1="95" y1="25" x2="95" y2="165" stroke-width="0.7" stroke-opacity="0.4"/>
>     <text x="95" y="21" fill="currentColor" stroke="none" font-size="9" text-anchor="middle">z (θ=0)</text>
>     <text x="168" y="98" fill="currentColor" stroke="none" font-size="9" text-anchor="start">ρ</text>
>     <path d="M 95.0 95.0 L 95.1 92.9 L 95.3 90.8 L 95.7 88.8 L 96.2 86.7 L 96.8 84.7 L 97.6 82.8 L 98.5 80.9 L 99.6 79.1 L 100.7 77.4 L 102.0 75.7 L 103.4 74.2 L 104.9 72.7 L 106.5 71.4 L 108.2 70.1 L 110.0 69.0 L 111.8 68.0 L 113.8 67.2 L 115.7 66.5 L 117.7 65.9 L 119.8 65.5 L 121.9 65.2 L 124.0 65.0 L 126.0 65.0 L 128.1 65.2 L 130.2 65.5 L 132.3 65.9 L 134.3 66.5 L 136.2 67.2 L 138.2 68.0 L 140.0 69.0 L 141.8 70.1 L 143.5 71.4 L 145.1 72.7 L 146.6 74.2 L 148.0 75.7 L 149.3 77.4 L 150.4 79.1 L 151.5 80.9 L 152.4 82.8 L 153.2 84.7 L 153.8 86.7 L 154.3 88.8 L 154.7 90.8 L 154.9 92.9 L 155.0 95.0 L 154.9 97.1 L 154.7 99.2 L 154.3 101.2 L 153.8 103.3 L 153.2 105.3 L 152.4 107.2 L 151.5 109.1 L 150.4 110.9 L 149.3 112.6 L 148.0 114.3 L 146.6 115.8 L 145.1 117.3 L 143.5 118.6 L 141.8 119.9 L 140.0 121.0 L 138.2 122.0 L 136.2 122.8 L 134.3 123.5 L 132.3 124.1 L 130.2 124.5 L 128.1 124.8 L 126.0 125.0 L 124.0 125.0 L 121.9 124.8 L 119.8 124.5 L 117.7 124.1 L 115.7 123.5 L 113.8 122.8 L 111.8 122.0 L 110.0 121.0 L 108.2 119.9 L 106.5 118.6 L 104.9 117.3 L 103.4 115.8 L 102.0 114.3 L 100.7 112.6 L 99.6 110.9 L 98.5 109.1 L 97.6 107.2 L 96.8 105.3 L 96.2 103.3 L 95.7 101.2 L 95.3 99.2 L 95.1 97.1 L 95.0 95.0 L 94.9 97.1 L 94.7 99.2 L 94.3 101.2 L 93.8 103.3 L 93.2 105.3 L 92.4 107.2 L 91.5 109.1 L 90.4 110.9 L 89.3 112.6 L 88.0 114.3 L 86.6 115.8 L 85.1 117.3 L 83.5 118.6 L 81.8 119.9 L 80.0 121.0 L 78.2 122.0 L 76.2 122.8 L 74.3 123.5 L 72.3 124.1 L 70.2 124.5 L 68.1 124.8 L 66.0 125.0 L 64.0 125.0 L 61.9 124.8 L 59.8 124.5 L 57.7 124.1 L 55.7 123.5 L 53.8 122.8 L 51.8 122.0 L 50.0 121.0 L 48.2 119.9 L 46.5 118.6 L 44.9 117.3 L 43.4 115.8 L 42.0 114.3 L 40.7 112.6 L 39.6 110.9 L 38.5 109.1 L 37.6 107.2 L 36.8 105.3 L 36.2 103.3 L 35.7 101.2 L 35.3 99.2 L 35.1 97.1 L 35.0 95.0 L 35.1 92.9 L 35.3 90.8 L 35.7 88.8 L 36.2 86.7 L 36.8 84.7 L 37.6 82.8 L 38.5 80.9 L 39.6 79.1 L 40.7 77.4 L 42.0 75.7 L 43.4 74.2 L 44.9 72.7 L 46.5 71.4 L 48.2 70.1 L 50.0 69.0 L 51.8 68.0 L 53.8 67.2 L 55.7 66.5 L 57.7 65.9 L 59.8 65.5 L 61.9 65.2 L 64.0 65.0 L 66.0 65.0 L 68.1 65.2 L 70.2 65.5 L 72.3 65.9 L 74.3 66.5 L 76.2 67.2 L 78.2 68.0 L 80.0 69.0 L 81.8 70.1 L 83.5 71.4 L 85.1 72.7 L 86.6 74.2 L 88.0 75.7 L 89.3 77.4 L 90.4 79.1 L 91.5 80.9 L 92.4 82.8 L 93.2 84.7 L 93.8 86.7 L 94.3 88.8 L 94.7 90.8 L 94.9 92.9 L 95.0 95.0 Z" stroke-width="1.5"/>
>     <text x="95" y="179" fill="currentColor" stroke="none" font-size="9" text-anchor="middle">Mặt phẳng E: f(θ)=|sin θ|</text>
>     <line x1="195" y1="95" x2="335" y2="95" stroke-width="0.7" stroke-opacity="0.4"/>
>     <line x1="265" y1="25" x2="265" y2="165" stroke-width="0.7" stroke-opacity="0.4"/>
>     <text x="265" y="21" fill="currentColor" stroke="none" font-size="9" text-anchor="middle">y (θ=0)</text>
>     <text x="338" y="98" fill="currentColor" stroke="none" font-size="9" text-anchor="start">x</text>
>     <path d="M 265.0 43.0 L 266.8 43.0 L 268.6 43.1 L 270.4 43.3 L 272.2 43.5 L 274.0 43.8 L 275.8 44.1 L 277.6 44.5 L 279.3 45.0 L 281.1 45.5 L 282.8 46.1 L 284.5 46.8 L 286.2 47.5 L 287.8 48.3 L 289.4 49.1 L 291.0 50.0 L 292.6 50.9 L 294.1 51.9 L 295.6 52.9 L 297.0 54.0 L 298.4 55.2 L 299.8 56.4 L 301.1 57.6 L 302.4 58.9 L 303.6 60.2 L 304.8 61.6 L 306.0 63.0 L 307.1 64.4 L 308.1 65.9 L 309.1 67.4 L 310.0 69.0 L 310.9 70.6 L 311.7 72.2 L 312.5 73.8 L 313.2 75.5 L 313.9 77.2 L 314.5 78.9 L 315.0 80.7 L 315.5 82.4 L 315.9 84.2 L 316.2 86.0 L 316.5 87.8 L 316.7 89.6 L 316.9 91.4 L 317.0 93.2 L 317.0 95.0 L 317.0 96.8 L 316.9 98.6 L 316.7 100.4 L 316.5 102.2 L 316.2 104.0 L 315.9 105.8 L 315.5 107.6 L 315.0 109.3 L 314.5 111.1 L 313.9 112.8 L 313.2 114.5 L 312.5 116.2 L 311.7 117.8 L 310.9 119.4 L 310.0 121.0 L 309.1 122.6 L 308.1 124.1 L 307.1 125.6 L 306.0 127.0 L 304.8 128.4 L 303.6 129.8 L 302.4 131.1 L 301.1 132.4 L 299.8 133.6 L 298.4 134.8 L 297.0 136.0 L 295.6 137.1 L 294.1 138.1 L 292.6 139.1 L 291.0 140.0 L 289.4 140.9 L 287.8 141.7 L 286.2 142.5 L 284.5 143.2 L 282.8 143.9 L 281.1 144.5 L 279.3 145.0 L 277.6 145.5 L 275.8 145.9 L 274.0 146.2 L 272.2 146.5 L 270.4 146.7 L 268.6 146.9 L 266.8 147.0 L 265.0 147.0 L 263.2 147.0 L 261.4 146.9 L 259.6 146.7 L 257.8 146.5 L 256.0 146.2 L 254.2 145.9 L 252.4 145.5 L 250.7 145.0 L 248.9 144.5 L 247.2 143.9 L 245.5 143.2 L 243.8 142.5 L 242.2 141.7 L 240.6 140.9 L 239.0 140.0 L 237.4 139.1 L 235.9 138.1 L 234.4 137.1 L 233.0 136.0 L 231.6 134.8 L 230.2 133.6 L 228.9 132.4 L 227.6 131.1 L 226.4 129.8 L 225.2 128.4 L 224.0 127.0 L 222.9 125.6 L 221.9 124.1 L 220.9 122.6 L 220.0 121.0 L 219.1 119.4 L 218.3 117.8 L 217.5 116.2 L 216.8 114.5 L 216.1 112.8 L 215.5 111.1 L 215.0 109.3 L 214.5 107.6 L 214.1 105.8 L 213.8 104.0 L 213.5 102.2 L 213.3 100.4 L 213.1 98.6 L 213.0 96.8 L 213.0 95.0 L 213.0 93.2 L 213.1 91.4 L 213.3 89.6 L 213.5 87.8 L 213.8 86.0 L 214.1 84.2 L 214.5 82.4 L 215.0 80.7 L 215.5 78.9 L 216.1 77.2 L 216.8 75.5 L 217.5 73.8 L 218.3 72.2 L 219.1 70.6 L 220.0 69.0 L 220.9 67.4 L 221.9 65.9 L 222.9 64.4 L 224.0 63.0 L 225.2 61.6 L 226.4 60.2 L 227.6 58.9 L 228.9 57.6 L 230.2 56.4 L 231.6 55.2 L 233.0 54.0 L 234.4 52.9 L 235.9 51.9 L 237.4 50.9 L 239.0 50.0 L 240.6 49.1 L 242.2 48.3 L 243.8 47.5 L 245.5 46.8 L 247.2 46.1 L 248.9 45.5 L 250.7 45.0 L 252.4 44.5 L 254.2 44.1 L 256.0 43.8 L 257.8 43.5 L 259.6 43.3 L 261.4 43.1 L 263.2 43.0 L 265.0 43.0 Z" stroke-width="1.5"/>
>     <text x="265" y="179" fill="currentColor" stroke="none" font-size="9" text-anchor="middle">Mặt phẳng H (θ=90°): tròn</text>
>   </g>
> </svg>

> **Question #2: Cường độ bức xạ $U$, độ tăng ích định hướng $G_d$ và độ định hướng $D$**
>
> Viết định nghĩa $U(\theta,\phi)$, $U_{\text{ave}}$, $G_d(\theta,\phi)$, $D$ và giá trị $D$ của anten đẳng hướng, lưỡng cực Hertz, lưỡng cực $\lambda/2$ và đơn cực $\lambda/4$.

> **Answer #2: Cường độ bức xạ $U$, độ tăng ích định hướng $G_d$ và độ định hướng $D$**
>
> $$U(\theta,\phi) = r^2 P_{\text{ave}}\ (\text{W/sr}), \qquad P_{\text{rad}} = \iint U(\theta,\phi)\,d\Omega, \qquad U_{\text{ave}} = \frac{P_{\text{rad}}}{4\pi}$$
>
> $$G_d(\theta,\phi) = \frac{U(\theta,\phi)}{U_{\text{ave}}} = \frac{4\pi U(\theta,\phi)}{P_{\text{rad}}} \implies P_{\text{ave}} = \frac{G_d(\theta,\phi)}{4\pi r^2}P_{\text{rad}}$$
>
> $$D = G_{d,\max} = \frac{U_{\max}}{U_{\text{ave}}} = \frac{4\pi U_{\max}}{P_{\text{rad}}}$$
>
> | Loại anten | Độ định hướng $D$ | $D$ (dB) |
> |---|---|---|
> | Anten đẳng hướng (lý tưởng) | $1$ | $0$ dB |
> | Lưỡng cực Hertz / vòng nhỏ | $1.5$ | $1.76$ dB |
> | Lưỡng cực $\lambda/2$ | $1.64$ | $2.15$ dB |
> | Đơn cực Hertz (trên PEC) | $3.0$ | $4.77$ dB |
> | Đơn cực $\lambda/4$ (trên PEC) | $3.28$ | $5.16$ dB |

> **Question #3: Độ tăng ích công suất $G_p$ và hiệu suất bức xạ $\eta_r$**
>
> Phân biệt $G_p$ với $G_d$, và viết công thức hiệu suất bức xạ $\eta_r$ theo $P_{\text{rad}}, P_{\text{in}}$ và $R_{\text{rad}}, R_l$.

> **Answer #3: Độ tăng ích công suất $G_p$ và hiệu suất bức xạ $\eta_r$**
>
> Công suất đưa vào anten: $P_{\text{in}} = P_l + P_{\text{rad}} = \frac{1}{2}|I_{\text{in}}|^2(R_l + R_{\text{rad}})$ ($R_l$ là điện trở tổn hao).
>
> $$G_p(\theta,\phi) = \frac{4\pi U(\theta,\phi)}{P_{\text{in}}}, \qquad \eta_r = \frac{G_p}{G_d} = \frac{P_{\text{rad}}}{P_{\text{in}}} = \frac{R_{\text{rad}}}{R_{\text{rad}} + R_l}$$
>
> Đổi sang decibel: $D(\text{dB}) = 10\log_{10} D$ và $G(\text{dB}) = 10\log_{10} G$.


### Bài 13.3: Mảng anten (Antenna Arrays)

#### Đề bài

Trình bày công thức: nguyên lý nhân giản đồ, hệ số mảng (Array Factor — $AF$) cho mảng 2 phần tử, mảng tuyến tính đều $N$ phần tử, điều kiện bức xạ ngang (broadside) / dọc trục (end-fire), và mảng nhị thức (binomial array) (Mục 13.7, trang 612–621).

> **Question #1: Nguyên lý nhân giản đồ và hệ số mảng 2 phần tử**
>
> Với mảng gồm 2 phần tử giống nhau đặt dọc trục $z$, cách nhau $d$, dòng $I_0\angle\alpha$ và $I_0\angle 0$, viết $AF$ và nguyên lý nhân giản đồ.

> **Answer #1: Nguyên lý nhân giản đồ và hệ số mảng 2 phần tử**
>
> Đặt $\psi = \beta d\cos\theta + \alpha$ (với $\beta = 2\pi/\lambda$):
>
> $$AF = 2\cos\left(\frac{\psi}{2}\right) e^{j\alpha/2} = 2\cos\left[\frac{1}{2}(\beta d\cos\theta + \alpha)\right] e^{j\alpha/2}$$
>
> Nguyên lý nhân giản đồ (pattern multiplication):
>
> $$\mathbf{E}_{\text{tổng}} = \mathbf{E}_{\text{đơn}} \times AF \implies \text{Giản đồ tổng} = \text{Giản đồ phần tử} \times \text{Giản đồ nhóm (}|AF|_n\text{)}$$

> **Question #2: Mảng tuyến tính đều $N$ phần tử và mảng nhị thức**
>
> Viết hệ số mảng $|AF|$ chuẩn hóa, hướng cực đại chính, hướng cực tiểu (null), điều kiện broadside/end-fire và mảng nhị thức $N$ phần tử.

> **Answer #2: Mảng tuyến tính đều $N$ phần tử và mảng nhị thức**
>
> **Mảng tuyến tính đều $N$ phần tử** (biên độ bằng nhau, lệch pha liên tiếp $\alpha$, cách đều $d$ trên trục $z$):
>
> $$|AF| = \left|\frac{\sin(N\psi/2)}{\sin(\psi/2)}\right|, \qquad |AF|_n = \frac{1}{N}\left|\frac{\sin(N\psi/2)}{\sin(\psi/2)}\right|, \qquad \psi = \beta d\cos\theta + \alpha$$
>
> - **Cực đại chính**: $\psi = 0 \implies \cos\theta = -\dfrac{\alpha}{\beta d}$.
> - **Điểm không (null)**: $\dfrac{N\psi}{2} = \pm k\pi$ ($k = 1, 2, \dots$, $k$ không là bội của $N$).
> - **Mảng bức xạ ngang (broadside, $\theta = 90^\circ$)**: $\alpha = 0$.
> - **Mảng bức xạ dọc trục (end-fire, $\theta = 0$ hoặc $180^\circ$)**: $\alpha = -\beta d$ (về $+z$) hoặc $\alpha = +\beta d$ (về $-z$).
>
> **Mảng nhị thức $N$ phần tử** (trọng số dòng theo hàng $N$ tam giác Pascal, triệt tiêu thùy phụ):
>
> $$|AF|_n = \left|\cos\left(\frac{\psi}{2}\right)\right|^{N-1}$$


### Bài 13.4: Diện tích hiệu dụng, phương trình Friis và phương trình radar

#### Đề bài

Trình bày công thức: diện tích hiệu dụng $A_e$, công suất thu cực đại, phương trình truyền sóng Friis, tiết diện tán xạ radar $\sigma$, phương trình radar đơn tĩnh/song tĩnh và các băng tần radar (Mục 13.8–13.9, trang 621–627).

> **Question #1: Diện tích hiệu dụng $A_e$ và công thức truyền sóng Friis**
>
> Viết quan hệ giữa $A_e$ và $G_d$ (hay $D$), giá trị $A_{e,\max}$ cho lưỡng cực Hertz và lưỡng cực $\lambda/2$, cùng công thức Friis.

> **Answer #1: Diện tích hiệu dụng $A_e$ và công thức truyền sóng Friis**
>
> Định nghĩa: $A_e = \dfrac{P_r}{P_{\text{ave}}}$. Khi phối hợp trở kháng hoàn toàn với tải thu: $P_r = \dfrac{|V_{oc}|^2}{8 R_{\text{rad}}}$.
>
> $$A_e(\theta,\phi) = \frac{\lambda^2}{4\pi}\,G_d(\theta,\phi), \qquad A_{e,\max} = \frac{\lambda^2}{4\pi}\,D$$
>
> - Lưỡng cực Hertz ($D = 1.5$): $A_{e,\max} = \dfrac{3\lambda^2}{8\pi}$.
> - Lưỡng cực $\lambda/2$ ($D = 1.64$): $A_{e,\max} = \dfrac{1.64\,\lambda^2}{4\pi} \approx 0.1305\,\lambda^2$.
>
> **Phương trình Friis** (áp dụng khi $r > 2d^2/\lambda$):
>
> $$P_r = G_{dr} G_{dt}\left(\frac{\lambda}{4\pi r}\right)^2 P_t$$

> **Question #2: Phương trình radar đơn tĩnh, song tĩnh và tầm xa cực đại**
>
> Định nghĩa tiết diện tán xạ $\sigma$ (RCS) và viết $P_r$, $r_{\max}$ cho radar đơn tĩnh (monostatic) và $P_r$ cho radar song tĩnh (bistatic).

> **Answer #2: Phương trình radar đơn tĩnh, song tĩnh và tầm xa cực đại**
>
> Tiết diện tán xạ mục tiêu: $\sigma = \lim_{r\to\infty} 4\pi r^2\dfrac{P_s}{P_i}$ (m$^2$).
>
> **Radar đơn tĩnh** (dùng chung 1 anten phát/thu, $r_1 = r_2 = r$, $G_{dt} = G_{dr} = G_d$, $A_e = \frac{\lambda^2}{4\pi}G_d$):
>
> $$P_r = \frac{A_e \sigma G_d P_{\text{rad}}}{(4\pi r^2)^2} = \frac{(\lambda G_d)^2 \sigma P_{\text{rad}}}{(4\pi)^3 r^4}$$
>
> Tầm xa cực đại (với công suất thu nhỏ nhất phát hiện được $P_{r,\min}$):
>
> $$r_{\max} = \left[\frac{\lambda^2 G_d^2 \sigma}{(4\pi)^3}\cdot\frac{P_{\text{rad}}}{P_{r,\min}}\right]^{1/4}$$
>
> **Radar song tĩnh** (phát và thu tách rời ở khoảng cách $r_1, r_2$):
>
> $$P_r = \frac{G_{dt} G_{dr}}{4\pi}\left(\frac{\lambda}{4\pi r_1 r_2}\right)^2 \sigma P_{\text{rad}}$$

> **Question #3: Các băng tần radar thông dụng (Bảng 13.1)**
>
> Liệt kê dải tần của UHF, L, S, C, X, Ku, K và Millimeter.

> **Answer #3: Các băng tần radar thông dụng (Bảng 13.1)**
>
> | Ký hiệu băng | Dải tần |
> |---|---|
> | UHF | 300–1000 MHz |
> | L | 1–2 GHz |
> | S | 2–4 GHz |
> | C | 4–8 GHz |
> | X | 8–12.5 GHz |
> | Ku | 12.5–18 GHz |
> | K | 18–26.5 GHz |
> | Millimeter | $> 35$ GHz |
