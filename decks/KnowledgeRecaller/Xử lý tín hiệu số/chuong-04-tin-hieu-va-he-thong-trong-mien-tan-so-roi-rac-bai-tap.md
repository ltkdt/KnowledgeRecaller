# Xử lý tín hiệu số

## Chương 4: Biểu diễn tín hiệu và hệ thống rời rạc trong miền tần số rời rạc

### Dạng 1: Biến đổi Fourier rời rạc với dãy tuần hoàn và tính trực giao

#### Đề bài

**Bài tập 4.1.** Hãy chứng minh tính trực giao (biểu thức 4.2.1.4) với $N$ nguyên dương và $r$ nguyên:

$$\sum_{n=0}^{N-1} e^{j\frac{2\pi}{N}nr} = \begin{cases} N & \text{với } r = lN \quad (l \in \mathbb{Z}) \\ 0 & r \text{ còn lại} \end{cases}$$

> **Question #1: Chứng minh tính trực giao của hệ mũ phức rời rạc $e^{j\frac{2\pi}{N}nr}$**
>
> Trình bày chứng minh đẳng thức $\sum_{n=0}^{N-1} e^{j\frac{2\pi}{N}nr} = N$ khi $r = lN$ và $= 0$ khi $r$ không chia hết cho $N$.

> **Answer #1: Chứng minh tính trực giao của hệ mũ phức rời rạc $e^{j\frac{2\pi}{N}nr}$**
>
> Xét hai trường hợp của số nguyên $r$:
>
> - **Trường hợp $r = lN$ ($l \in \mathbb{Z}$):** khi đó $e^{j\frac{2\pi}{N}n(lN)} = e^{j2\pi nl} = 1$ với mọi $n$. Tổng gồm $N$ số hạng bằng $1$:
>
> $$\sum_{n=0}^{N-1} 1 = N$$
>
> - **Trường hợp $r \ne lN$ ($N \nmid r$):** đây là cấp số nhân công bội $q = e^{j\frac{2\pi r}{N}} \ne 1$. Áp dụng công thức tổng cấp số nhân:
>
> $$\sum_{n=0}^{N-1} q^n = \frac{1 - q^N}{1 - q} = \frac{1 - e^{j2\pi r}}{1 - e^{j\frac{2\pi r}{N}}} = \frac{1 - 1}{1 - e^{j\frac{2\pi r}{N}}} = 0$$
>
> Đẳng thức đã được chứng minh.

#### Đề bài

**Bài tập 4.2.** Giả sử $\tilde{x}(n)$ là một dãy tuần hoàn chu kỳ $N$ và $\tilde{X}_1(k)_N = DFT_1[\tilde{x}(n)_N]$ là dãy tuần hoàn chu kỳ $N$. Ta cũng có thể coi $\tilde{x}(n)$ như một dãy tuần hoàn chu kỳ $2N$ với $\tilde{X}_2(k)_{2N} = DFT_2[\tilde{x}(n)_{2N}]$. Hãy tìm $\tilde{X}_2(k)_{2N}$ theo hàm của $\tilde{X}_1(k)_N$.

> **Question #1: Quan hệ giữa $\tilde{X}_2(k)_{2N}$ và $\tilde{X}_1(k)_N$ khi xem chu kỳ là $2N$**
>
> Biểu diễn DFT chu kỳ $2N$ của dãy tuần hoàn chu kỳ $N$ theo DFT chu kỳ $N$ của nó.

> **Answer #1: Quan hệ giữa $\tilde{X}_2(k)_{2N}$ và $\tilde{X}_1(k)_N$ khi xem chu kỳ là $2N$**
>
> Theo định nghĩa DFT chu kỳ $2N$, tách tổng thành hai nửa $[0, N-1]$ và $[N, 2N-1]$:
>
> $$\tilde{X}_2(k)_{2N} = \sum_{n=0}^{2N-1} \tilde{x}(n)\,e^{-j\frac{2\pi}{2N}kn} = \sum_{n=0}^{N-1} \tilde{x}(n)\,e^{-j\frac{\pi}{N}kn} + \sum_{n=N}^{2N-1} \tilde{x}(n)\,e^{-j\frac{\pi}{N}kn}$$
>
> Ở tổng thứ hai, đặt $m = n - N$. Do $\tilde{x}(m + N) = \tilde{x}(m)$ và $e^{-j\pi k} = (-1)^k$:
>
> $$\tilde{X}_2(k)_{2N} = \left[1 + (-1)^k\right]\sum_{n=0}^{N-1} \tilde{x}(n)\,e^{-j\frac{\pi}{N}kn}$$
>
> - Khi $k$ **lẻ**: $1 + (-1)^k = 0 \implies \tilde{X}_2(k)_{2N} = 0$.
> - Khi $k$ **chẵn** ($k = 2r$): $1 + (-1)^k = 2$ và $e^{-j\frac{\pi}{N}(2r)n} = e^{-j\frac{2\pi}{N}rn} = W_N^{rn}$, suy ra $\tilde{X}_2(2r)_{2N} = 2\,\tilde{X}_1(r)_N$.
>
> **Kết luận:**
>
> $$\tilde{X}_2(k)_{2N} = \begin{cases} 2\,\tilde{X}_1\left(\dfrac{k}{2}\right)_N & k \text{ chẵn} \\ 0 & k \text{ lẻ} \end{cases}$$

#### Đề bài

**Bài tập 4.3.** Cho $\tilde{x}(n)$ tuần hoàn chu kỳ $N$ và $\tilde{X}(k) = DFT[\tilde{x}(n)]$. Hãy tìm $\tilde{x}_1(l) = DFT[\tilde{X}(k)]$ theo hàm của $\tilde{x}(l)$.

> **Question #1: Tính chất đối ngẫu của DFT tuần hoàn ($DFT[\tilde{X}(k)]$)**
>
> Biểu diễn $\tilde{x}_1(l) = DFT[\tilde{X}(k)]$ theo $\tilde{x}(l)$.

> **Answer #1: Tính chất đối ngẫu của DFT tuần hoàn ($DFT[\tilde{X}(k)]$)**
>
> Áp dụng định nghĩa DFT thuận (với $W_N = e^{-j\frac{2\pi}{N}}$):
>
> $$\tilde{x}_1(l) = \sum_{k=0}^{N-1} \tilde{X}(k)\,W_N^{kl} = \sum_{k=0}^{N-1}\left[\sum_{n=0}^{N-1} \tilde{x}(n)\,W_N^{kn}\right] W_N^{kl}$$
>
> Hoán đổi hai tổng:
>
> $$\tilde{x}_1(l) = \sum_{n=0}^{N-1} \tilde{x}(n)\left[\sum_{k=0}^{N-1} W_N^{k(n + l)}\right]$$
>
> Theo tính trực giao (BT 4.1), tổng trong ngoặc bằng $N$ khi $n + l \equiv 0 \pmod N$ (tức $n \equiv -l \equiv N - l \pmod N$) và bằng $0$ với các $n$ còn lại. Do đó:
>
> $$\tilde{x}_1(l) = N\,\tilde{x}(-l) = N\,\tilde{x}(N - l)$$

#### Đề bài

**Bài tập 4.4.** Cho hai dãy tuần hoàn: $\tilde{x}(n)$ có chu kỳ $N$, $\tilde{y}(n)$ có chu kỳ $M$ ($N \ne M$), và $\tilde{w}(n) = \tilde{x}(n) + \tilde{y}(n)$.

- a) Tìm chu kỳ của $\tilde{w}(n)$.
- b) Tìm $\tilde{W}(k)$ theo hàm của $\tilde{X}(k)$ và $\tilde{Y}(k)$.

> **Question #1: Câu a (Chu kỳ cơ bản của tổng hai dãy tuần hoàn)**
>
> Xác định chu kỳ $L$ của $\tilde{w}(n) = \tilde{x}(n) + \tilde{y}(n)$.

> **Answer #1: Câu a (Chu kỳ cơ bản của tổng hai dãy tuần hoàn)**
>
> Để $\tilde{w}(n + L) = \tilde{w}(n)$ với mọi $n$ tổng quát, $L$ phải đồng thời là bội số nguyên dương của cả $N$ và $M$. Do đó chu kỳ nhỏ nhất là **bội số chung nhỏ nhất** của $N$ và $M$:
>
> $$L = \text{BCNN}(N, M)$$
>
> Đặt hai số nguyên dương $p = \dfrac{L}{N}$ và $q = \dfrac{L}{M}$ (khi đó $L = pN = qM$).

> **Question #2: Câu b (Biểu diễn $\tilde{W}(k)_L$ theo $\tilde{X}(k)_N$ và $\tilde{Y}(k)_M$)**
>
> Tìm $\tilde{W}(k)_L = DFT_L[\tilde{w}(n)]$ theo $\tilde{X}(k)_N$ và $\tilde{Y}(k)_M$ với $L = \text{BCNN}(N, M)$, $p = L/N$, $q = L/M$.

> **Answer #2: Câu b (Biểu diễn $\tilde{W}(k)_L$ theo $\tilde{X}(k)_N$ và $\tilde{Y}(k)_M$)**
>
> Theo tính tuyến tính của DFT chu kỳ $L$: $\tilde{W}(k)_L = \tilde{X}_L(k) + \tilde{Y}_L(k)$.
>
> Khai triển tổng quát hóa của BT 4.2 cho $\tilde{x}(n)$ lặp lại $p$ lần trong một chu kỳ $L = pN$:
>
> $$\tilde{X}_L(k) = \sum_{r=0}^{p-1}\sum_{n=0}^{N-1} \tilde{x}(n)\,e^{-j\frac{2\pi}{pN}k(n + rN)} = \left(\sum_{r=0}^{p-1} e^{-j\frac{2\pi}{p}kr}\right)\sum_{n=0}^{N-1} \tilde{x}(n)\,e^{-j\frac{2\pi}{pN}kn}$$
>
> Theo BT 4.1, tổng nhân tử bằng $p$ khi $p \mid k$ và bằng $0$ khi $p \nmid k$:
>
> $$\tilde{X}_L(k) = \begin{cases} p\,\tilde{X}\left(\dfrac{k}{p}\right)_N & p \mid k \\ 0 & p \nmid k \end{cases}, \qquad \tilde{Y}_L(k) = \begin{cases} q\,\tilde{Y}\left(\dfrac{k}{q}\right)_M & q \mid k \\ 0 & q \nmid k \end{cases}$$
>
> **Kết luận:** $\tilde{W}(k)_L = \tilde{X}_L(k) + \tilde{Y}_L(k)$ (mỗi phổ được giãn ra tương ứng $p$ và $q$ lần, chèn các mẫu $0$ xen kẽ rồi nhân hệ số $p$ và $q$).


### Dạng 2: Biến đổi Fourier rời rạc (DFT) và các tính chất với dãy hữu hạn

#### Đề bài

**Bài tập 4.5.** Một tín hiệu tiếng nói có bề rộng phổ là $20\text{ kHz}$ được lấy mẫu bằng tần số Nyquist ($f_s = f_{\text{Nyquist}}$), một DFT được tính trên $4096$ mẫu của $x(n)$. Hãy tính khoảng cách tần số giữa hai mẫu liên tiếp $X(k)$ và $X(k+1)$.

> **Question #1: Tính độ phân giải tần số của DFT 4096 điểm**
>
> Tính khoảng cách tần số $\Delta f$ (theo Hz) và khoảng cách tần số góc chuẩn hóa $\Delta\omega$ (theo rad) giữa $X(k)$ và $X(k+1)$.

> **Answer #1: Tính độ phân giải tần số của DFT 4096 điểm**
>
> Tần số lấy mẫu Nyquist ứng với bề rộng phổ $B = 20\text{ kHz}$ là:
>
> $$f_s = f_{\text{Nyquist}} = 2B = 40\text{ kHz} = 40000\text{ Hz}$$
>
> Với DFT $N = 4096$ điểm, khoảng cách tần số giữa hai mẫu kề nhau là:
>
> $$\Delta f = \frac{f_s}{N} = \frac{40000}{4096} = \frac{625}{64} \approx 9{,}7656\text{ Hz}$$
>
> Khoảng cách tần số góc chuẩn hóa tương ứng:
>
> $$\Delta\omega = \frac{2\pi}{N} = \frac{2\pi}{4096} = \frac{\pi}{2048}\text{ rad}$$

#### Đề bài

**Bài tập 4.6.** Tính DFT với chiều dài $N = 16$ của hai dãy sau:

$$x_1(n)_{16} = \begin{cases} 1 & n = 0, 1, 2, 14, 15 \\ 0 & 3 \le n \le 13 \end{cases}, \qquad x_2(n)_{16} = \begin{cases} 1 & 0 \le n \le 4 \\ 0 & 5 \le n \le 15 \end{cases}$$

Hãy so sánh kết quả và rút ra nhận xét.

> **Question #1: Tính DFT 16 điểm $X_1(k)_{16}$ và $X_2(k)_{16}$**
>
> Tính biểu thức gọn của $X_1(k)_{16}$ và $X_2(k)_{16}$ với $0 \le k \le 15$.

> **Answer #1: Tính DFT 16 điểm $X_1(k)_{16}$ và $X_2(k)_{16}$**
>
> **1. Tính $X_1(k)_{16}$:** nhờ tính tuần hoàn chu kỳ $16$, hai mẫu $n = 14, 15$ tương đương $n = -2, -1$:
>
> $$X_1(k)_{16} = \sum_{n=-2}^{2} W_{16}^{kn} = e^{j\frac{2\pi k}{16}\cdot 2} + e^{j\frac{2\pi k}{16}} + 1 + e^{-j\frac{2\pi k}{16}} + e^{-j\frac{2\pi k}{16}\cdot 2}$$
>
> Thu gọn thành hàm Dirichlet:
>
> $$X_1(k)_{16} = \begin{cases} 5 & k = 0 \\ \dfrac{\sin\left(\frac{5\pi k}{16}\right)}{\sin\left(\frac{\pi k}{16}\right)} & 1 \le k \le 15 \end{cases}$$
>
> **2. Tính $X_2(k)_{16}$:**
>
> $$X_2(k)_{16} = \sum_{n=0}^{4} W_{16}^{kn} = \frac{1 - e^{-j\frac{2\pi}{16}\cdot 5k}}{1 - e^{-j\frac{2\pi}{16}k}} = e^{-j\frac{\pi k}{4}}\,\frac{\sin\left(\frac{5\pi k}{16}\right)}{\sin\left(\frac{\pi k}{16}\right)} \qquad (X_2(0) = 5)$$

> **Question #2: So sánh $X_1(k)_{16}$ và $X_2(k)_{16}$ và rút ra nhận xét**
>
> Nêu mối liên hệ giữa $x_1(n)_{16}$ và $x_2(n)_{16}$ dẫn đến sự giống/khác nhau giữa phổ biên độ và phổ pha của chúng.

> **Answer #2: So sánh $X_1(k)_{16}$ và $X_2(k)_{16}$ và rút ra nhận xét**
>
> - Dãy $x_2(n)_{16}$ chính là $x_1(n)_{16}$ **dịch vòng sang phải $2$ mẫu**: $x_2(n)_{16} = x_1((n - 2)\bmod 16)$.
> - Do tính chất dịch vòng DFT, hai phổ có **cùng phổ biên độ**: $|X_2(k)_{16}| = |X_1(k)_{16}|$.
> - Hai phổ chỉ khác nhau ở **thành phần pha tuyến tính** $W_{16}^{2k} = e^{-j\frac{\pi k}{4}}$: $\arg[X_2(k)] = \arg[X_1(k)] - \frac{\pi k}{4}$ (theo mod $2\pi$).
> - Vì $x_1(n)_{16}$ đối xứng vòng quanh $n = 0$ nên $X_1(k)_{16}$ **hoàn toàn thực** (pha chỉ nhận $0$ hoặc $\pi$).

#### Đề bài

**Bài tập 4.7.** Cho dãy $x_1(n)$ chiều dài hữu hạn $N$. Tạo dãy mới $x_2(n)$ chiều dài $MN$ như sau:

$$x_2(n) = \begin{cases} x_1\left(\dfrac{n}{M}\right) & n \equiv 0 \pmod M \\ 0 & n \text{ còn lại} \end{cases}$$

Hãy tìm $X_2(k)_{MN}$ theo hàm của $X_1(k)_N$.

> **Question #1: DFT của dãy nội suy chèn $M - 1$ mẫu $0$**
>
> Biểu diễn $X_2(k)_{MN}$ theo $X_1(k)_N$ với $0 \le k \le MN - 1$.

> **Answer #1: DFT của dãy nội suy chèn $M - 1$ mẫu $0$**
>
> Theo định nghĩa DFT $MN$ điểm, chỉ giữ lại các chỉ số $n = mM$ ($0 \le m \le N - 1$):
>
> $$X_2(k)_{MN} = \sum_{m=0}^{N-1} x_1(m)\,W_{MN}^{k(mM)} = \sum_{m=0}^{N-1} x_1(m)\,e^{-j\frac{2\pi}{MN}kmM} = \sum_{m=0}^{N-1} x_1(m)\,W_N^{km}$$
>
> Do $W_N^{km}$ tuần hoàn theo $k$ với chu kỳ $N$:
>
> $$X_2(k)_{MN} = X_1(k \bmod N)_N, \qquad 0 \le k \le MN - 1$$
>
> Nghĩa là phổ $X_2(k)_{MN}$ thu được bằng cách **lặp lại tuần hoàn phổ $X_1(k)_N$ đúng $M$ lần** (giữ nguyên biên độ).

#### Đề bài

**Bài tập 4.8.** Cho dãy $x_1(n)$ chiều dài hữu hạn $N$. Tạo dãy $x_2(n) = (-1)^n x_1(n)$ cũng có chiều dài $N$. Hãy tìm $X_2(k)_N$ theo hàm của $X_1(k)_N$.

> **Question #1: DFT của dãy điều chế $x_2(n) = (-1)^n x_1(n)$**
>
> Biểu diễn $X_2(k)_N$ theo $X_1(k)_N$ (phân biệt trường hợp $N$ chẵn và lưu ý khi $N$ lẻ).

> **Answer #1: DFT của dãy điều chế $x_2(n) = (-1)^n x_1(n)$**
>
> Ta có $(-1)^n = e^{j\pi n}$.
>
> - **Với $N$ chẵn:** $e^{j\pi n} = e^{j\frac{2\pi}{N}\cdot\frac{N}{2}n} = W_N^{-\frac{N}{2}n}$. Áp dụng tính chất dịch tần số vòng của DFT:
>
> $$X_2(k)_N = \sum_{n=0}^{N-1} x_1(n)\,W_N^{\left(k - \frac{N}{2}\right)n} = X_1\left(\left(k - \frac{N}{2}\right) \bmod N\right)_N$$
>
> Nghĩa là phổ $X_2(k)_N$ thu được bằng cách **dịch vòng phổ $X_1(k)_N$ đi $\frac{N}{2}$ mẫu** (hoán đổi nửa đầu và nửa sau của mảng DFT).
>
> - **Lưu ý khi $N$ lẻ:** $\frac{N}{2}$ không nguyên nên không thể viết theo chỉ số nguyên của DFT $N$ điểm mà viết qua phổ liên tục: $X_2(k)_N = X_1\left(e^{j\left(\frac{2\pi k}{N} - \pi\right)}\right)$.

#### Đề bài

**Bài tập 4.9.** Cho dãy $x_1(n)$ chiều dài hữu hạn $N$. Tạo dãy $x_2(n)$ chiều dài $MN$ như sau:

$$x_2(n) = \tilde{x}_1(-n - 1)\,\text{rect}_{MN}(n)$$

- a) Cho một ví dụ về $x_1(n)$ và $x_2(n)$.
- b) Hãy tìm $X_2(k)_{MN}$ theo hàm của $X_1(k)_N$.

> **Question #1: Câu a (Ví dụ minh họa $x_1(n)$ và $x_2(n)$)**
>
> Đưa ra một ví dụ số cụ thể để minh họa quy luật tạo $x_2(n) = \tilde{x}_1(-n - 1)\,\text{rect}_{MN}(n)$.

> **Answer #1: Câu a (Ví dụ minh họa $x_1(n)$ và $x_2(n)$)**
>
> Chọn $N = 3$, $M = 2$ (chiều dài $MN = 6$) và $x_1(n) = \{1, 2, 3\}$ ($n = 0, 1, 2$).
>
> Tính $\tilde{x}_1(-n - 1) = x_1((-n - 1)\bmod 3)$ cho $n = 0 \dots 5$:
>
> - $n = 0$: $x_1(2) = 3$; $n = 1$: $x_1(1) = 2$; $n = 2$: $x_1(0) = 1$.
> - $n = 3$: $x_1(2) = 3$; $n = 4$: $x_1(1) = 2$; $n = 5$: $x_1(0) = 1$.
>
> Vậy $x_2(n) = \{3, 2, 1,\; 3, 2, 1\}$ — tức là **đảo ngược $x_1(n)$ trên $[0, N-1]$ rồi lặp lại đúng $M$ lần**.

> **Question #2: Câu b (Biểu diễn $X_2(k)_{MN}$ theo $X_1(k)_N$)**
>
> Tìm biểu thức tổng quát của $X_2(k)_{MN}$ theo $X_1(k)_N$ với $0 \le k \le MN - 1$.

> **Answer #2: Câu b (Biểu diễn $X_2(k)_{MN}$ theo $X_1(k)_N$)**
>
> Trước hết tìm DFT $N$ điểm của $y(n) = x_1((-n - 1)\bmod N)$: đặt $m = (-n - 1)\bmod N \iff n \equiv -m - 1 \pmod N$:
>
> $$Y(l)_N = \sum_{m=0}^{N-1} x_1(m)\,W_N^{l(-m - 1)} = W_N^{-l}\sum_{m=0}^{N-1} x_1(m)\,W_N^{(-l)m} = W_N^{-l}\,X_1((-l)\bmod N)_N$$
>
> Vì $x_2(n)$ là sự lặp lại $M$ lần của $y(n)$, áp dụng kết quả tổng quát hóa BT 4.2/4.4:
>
> $$X_2(k)_{MN} = \begin{cases} M\,W_N^{-k/M}\,X_1\left(\left(-\dfrac{k}{M}\right)\bmod N\right)_N & M \mid k \\ 0 & M \nmid k \end{cases}$$
>
> *(Nếu $x_1(n)$ thực thì $X_1((-l)\bmod N) = X_1^*(l)$, nên $X_2(lM)_{MN} = M\,W_N^{-l}\,X_1^*(l)_N$.)*

#### Đề bài

**Bài tập 4.10.** Cho dãy $x_1(n)$ chiều dài hữu hạn $N$ và dãy $x_2(n) = x_1(n)\cdot x_1(2n)$ (xét theo chỉ số vòng $x_1((2n)\bmod N)$). Hãy tìm $X_2(k)_N$ theo hàm của $X_1(k)_N$.

> **Question #1: DFT của $x_2(n) = x_1(n)\cdot x_1((2n)\bmod N)$**
>
> Biểu diễn $X_2(k)_N$ theo $X_1(k)_N$ cho cả hai trường hợp $N$ chẵn và $N$ lẻ.

> **Answer #1: DFT của $x_2(n) = x_1(n)\cdot x_1((2n)\bmod N)$**
>
> Đặt $y(n) = x_1((2n)\bmod N)$. Theo định lý nhân hai dãy trong miền DFT:
>
> $$X_2(k)_N = \frac{1}{N}\left[X_1(k)_N (*)_N Y(k)_N\right] = \frac{1}{N}\sum_{r=0}^{N-1} X_1((k - r)\bmod N)\,Y(r)_N$$
>
> Tính $Y(r)_N$ theo tính chẵn lẻ của $N$:
>
> - **Với $N$ chẵn:** $y(n)$ lặp lại với chu kỳ $\frac{N}{2}$ và chỉ dùng các mẫu chẵn của $x_1$. Tách tổng:
>
> $$Y(r)_N = \begin{cases} X_1\left(\dfrac{r}{2}\right)_N + X_1\left(\dfrac{r}{2} + \dfrac{N}{2}\right)_N & r \text{ chẵn} \\ 0 & r \text{ lẻ} \end{cases}$$
>
> Đặt $r = 2m$ ($0 \le m \le \frac{N}{2} - 1$):
>
> $$X_2(k)_N = \frac{1}{N}\sum_{m=0}^{\frac{N}{2}-1} X_1((k - 2m)\bmod N)\left[X_1(m)_N + X_1\left(m + \frac{N}{2}\right)_N\right]$$
>
> - **Với $N$ lẻ:** $2$ có nghịch đảo modulo $N$ là $2^{-1} \equiv \dfrac{N + 1}{2} \pmod N$. Đặt $p = (2n)\bmod N \iff n \equiv p\frac{N+1}{2} \pmod N$:
>
> $$Y(r)_N = X_1\left(\left(r\cdot\frac{N + 1}{2}\right)\bmod N\right)_N$$
>
> Suy ra:
>
> $$X_2(k)_N = \frac{1}{N}\sum_{m=0}^{N-1} X_1((k - m)\bmod N)\,X_1\left(\left(m\cdot\frac{N + 1}{2}\right)\bmod N\right)_N$$

#### Đề bài

**Bài tập 4.11.** Cho dãy $x_1(n)$ chiều dài hữu hạn $N$ ($N$ chẵn). Tạo dãy mới chiều dài $\dfrac{N}{2}$ như sau:

$$x_2(n) = \begin{cases} x_1(n) + x_1\left(n + \dfrac{N}{2}\right) & 0 \le n \le \dfrac{N}{2} - 1 \\ 0 & n \text{ còn lại} \end{cases}$$

Hãy tìm $X_2(k)_{N/2}$ theo hàm của $X_1(k)_N$.

> **Question #1: DFT $\frac{N}{2}$ điểm của dãy gập đôi $x_2(n) = x_1(n) + x_1(n + N/2)$**
>
> Biểu diễn $X_2(k)_{N/2}$ theo $X_1(k)_N$ với $0 \le k \le \frac{N}{2} - 1$.

> **Answer #1: DFT $\frac{N}{2}$ điểm của dãy gập đôi $x_2(n) = x_1(n) + x_1(n + N/2)$**
>
> Áp dụng định nghĩa DFT $\frac{N}{2}$ điểm (chú ý $W_{N/2} = W_N^2$ và $W_N^{2k(n + N/2)} = W_N^{2kn}\cdot e^{-j2\pi k} = W_N^{2kn}$):
>
> $$\begin{aligned} X_2(k)_{N/2} &= \sum_{n=0}^{\frac{N}{2}-1}\left[x_1(n) + x_1\left(n + \frac{N}{2}\right)\right] W_{N/2}^{kn} \\ &= \sum_{n=0}^{\frac{N}{2}-1} x_1(n)\,W_N^{2kn} + \sum_{n=0}^{\frac{N}{2}-1} x_1\left(n + \frac{N}{2}\right) W_N^{2k\left(n + \frac{N}{2}\right)} \\ &= \sum_{n=0}^{N-1} x_1(n)\,W_N^{2kn} = X_1(2k)_N \end{aligned}$$
>
> **Kết luận:** $X_2(k)_{N/2} = X_1(2k)_N$ ($0 \le k \le \frac{N}{2} - 1$) — chỉ lấy các mẫu chỉ số **chẵn** của $X_1(k)_N$.

#### Đề bài

**Bài tập 4.12.** Cho dãy $x(n)$ có chiều dài hữu hạn $N$. Chứng minh rằng:

$$x(-n)_N = x(N - n)_N$$

> **Question #1: Chứng minh tính đồng dư $x(-n)_N = x(N - n)_N$**
>
> Giải thích tại sao $x(-n)_N = x(N - n)_N$ đối với dãy hữu hạn chiều dài $N$.

> **Answer #1: Chứng minh tính đồng dư $x(-n)_N = x(N - n)_N$**
>
> Theo định nghĩa mở rộng tuần hoàn chu kỳ $N$: $x(m)_N = \tilde{x}(m) = x(m \bmod N)$.
>
> Do $(N - n) - (-n) = N$ là bội số nguyên của $N$, hai chỉ số $-n$ và $N - n$ đồng dư theo modulo $N$:
>
> $$(-n) \bmod N = (N - n) \bmod N$$
>
> Vì vậy:
>
> $$x(-n)_N = \tilde{x}(-n) = \tilde{x}(N - n) = x(N - n)_N$$
>
> Đặc biệt, trên đoạn chính $0 \le n \le N - 1$: $x(0)_N$ giữ nguyên tại $n = 0$, và $x(-n)_N = x(N - n)$ với $1 \le n \le N - 1$.

#### Đề bài

**Bài tập 4.13.** Cho dãy $x(n)$ chiều dài hữu hạn $N$, $X(k)_N = DFT[x(n)_N]$. Nếu $x(n)$ thỏa mãn tính phản đối xứng:

$$x(n) = -x(N - 1 - n) \qquad (0 \le n \le N - 1)$$

Hãy tìm $X(0)_N$.

> **Question #1: Tìm thành phần DC $X(0)_N$ của dãy phản đối xứng**
>
> Chứng minh giá trị của $X(0)_N$ khi $x(n) = -x(N - 1 - n)$.

> **Answer #1: Tìm thành phần DC $X(0)_N$ của dãy phản đối xứng**
>
> Theo định nghĩa DFT tại $k = 0$:
>
> $$X(0)_N = \sum_{n=0}^{N-1} x(n) = -\sum_{n=0}^{N-1} x(N - 1 - n)$$
>
> Đổi biến $m = N - 1 - n$ (khi $n$ chạy từ $0$ đến $N - 1$ thì $m$ chạy từ $N - 1$ về $0$):
>
> $$X(0)_N = -\sum_{m=0}^{N-1} x(m) = -X(0)_N \implies 2X(0)_N = 0 \implies X(0)_N = 0$$

#### Đề bài

**Bài tập 4.14.** Cho dãy $x(n)$ chiều dài hữu hạn $N$ ($N$ chẵn), $X(k)_N = DFT[x(n)_N]$. Nếu $x(n)$ thỏa mãn tính đối xứng:

$$x(n) = x(N - 1 - n) \qquad (0 \le n \le N - 1)$$

Hãy tính $X\left(\dfrac{N}{2}\right)_N$.

> **Question #1: Tìm mẫu Nyquist $X(N/2)_N$ của dãy đối xứng chiều dài chẵn**
>
> Chứng minh giá trị của $X\left(\frac{N}{2}\right)_N$ khi $N$ chẵn và $x(n) = x(N - 1 - n)$.

> **Answer #1: Tìm mẫu Nyquist $X(N/2)_N$ của dãy đối xứng chiều dài chẵn**
>
> Thay $k = \dfrac{N}{2}$ vào định nghĩa DFT (lưu ý $W_N^{\frac{N}{2}n} = e^{-j\pi n} = (-1)^n$):
>
> $$X\left(\frac{N}{2}\right)_N = \sum_{n=0}^{N-1} (-1)^n\,x(n) = \sum_{n=0}^{N-1} (-1)^n\,x(N - 1 - n)$$
>
> Đổi biến $m = N - 1 - n \implies n = N - 1 - m$. Vì $N$ chẵn nên $(-1)^{N - 1 - m} = (-1)^N (-1)^{-1} (-1)^{-m} = -(-1)^m$:
>
> $$X\left(\frac{N}{2}\right)_N = -\sum_{m=0}^{N-1} (-1)^m\,x(m) = -X\left(\frac{N}{2}\right)_N \implies X\left(\frac{N}{2}\right)_N = 0$$

#### Đề bài

**Bài tập 4.18.** Cho hai dãy $x_1(n)$ (dài $N$) và $x_2(n)$ (dài $2N$) tạo bằng cách ghép đối xứng như trên Hình BT 4.18a và 4.18b. Hãy tìm $X_2(k)_{2N}$ theo hàm của $X_1$.

> **Question #1: Câu a (Tìm $X_2(k)_{2N}$ cho Hình BT 4.18a)**
>
> Tìm biểu thức $X_{2a}(k)_{2N}$ ($0 \le k \le 2N - 1$) cho tín hiệu $x_2(n)$ ghép từ $x_1(n)$ và bản lật $x_1(2N - 1 - n)$:
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 470 115" width="470" height="115">
>   <g stroke="currentColor" fill="none" stroke-width="1.4">
>     <line x1="20" y1="84" x2="170" y2="84"/>
>     <polygon points="170,84 162,80 162,88" fill="currentColor" stroke="none"/>
>     <line x1="45" y1="98" x2="45" y2="16"/>
>     <polygon points="45,16 41,24 49,24" fill="currentColor" stroke="none"/>
>     <line x1="45" y1="36" x2="125" y2="56" stroke-dasharray="5,4" stroke-width="1.2"/>
>     <line x1="125" y1="84" x2="125" y2="56"/>
>     <line x1="210" y1="84" x2="450" y2="84"/>
>     <polygon points="450,84 442,80 442,88" fill="currentColor" stroke="none"/>
>     <line x1="235" y1="98" x2="235" y2="16"/>
>     <polygon points="235,16 231,24 239,24" fill="currentColor" stroke="none"/>
>     <line x1="235" y1="36" x2="315" y2="56" stroke-dasharray="5,4" stroke-width="1.2"/>
>     <line x1="315" y1="84" x2="315" y2="56"/>
>     <line x1="335" y1="84" x2="335" y2="56"/>
>     <line x1="335" y1="56" x2="415" y2="36" stroke-dasharray="5,4" stroke-width="1.2"/>
>     <line x1="415" y1="84" x2="415" y2="36"/>
>   </g>
>   <g fill="currentColor" stroke="none">
>     <circle cx="45" cy="36" r="2.8"/>
>     <circle cx="125" cy="56" r="2.8"/>
>     <circle cx="235" cy="36" r="2.8"/>
>     <circle cx="315" cy="56" r="2.8"/>
>     <circle cx="335" cy="56" r="2.8"/>
>     <circle cx="415" cy="36" r="2.8"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="11" text-anchor="middle">
>     <text x="68" y="25">x₁(n)</text>
>     <text x="45" y="102">0</text>
>     <text x="125" y="102">N-1</text>
>     <text x="167" y="102">n</text>
>     <text x="258" y="25">x₂(n)</text>
>     <text x="235" y="102">0</text>
>     <text x="313" y="102">N-1</text>
>     <text x="339" y="102">N</text>
>     <text x="415" y="102">2N-1</text>
>     <text x="447" y="102">n</text>
>   </g>
> </svg>

> **Answer #1: Câu a (Tìm $X_2(k)_{2N}$ cho Hình BT 4.18a)**
>
> Từ hình vẽ ta có:
>
> $$x_{2a}(n) = \begin{cases} x_1(n) & 0 \le n \le N - 1 \\ x_1(2N - 1 - n) & N \le n \le 2N - 1 \end{cases}$$
>
> Tách tổng DFT $2N$ điểm thành hai nửa và đặt $m = 2N - 1 - n$ ở nửa sau (chú ý $e^{-j\frac{\pi k}{N}(2N - 1 - m)} = e^{j\frac{\pi k}{N}} e^{j\frac{\pi k}{N}m}$):
>
> $$\begin{aligned} X_{2a}(k)_{2N} &= \sum_{n=0}^{N-1} x_1(n)\,e^{-j\frac{\pi k}{N}n} + e^{j\frac{\pi k}{N}}\sum_{m=0}^{N-1} x_1(m)\,e^{j\frac{\pi k}{N}m} \\ &= X_1\left(e^{j\frac{\pi k}{N}}\right) + e^{j\frac{\pi k}{N}}\,X_1\left(e^{-j\frac{\pi k}{N}}\right), \qquad 0 \le k \le 2N - 1 \end{aligned}$$
>
> **Biểu diễn trực tiếp qua DFT $N$ điểm tại $k = 2r$ chẵn:**
>
> $$X_{2a}(2r)_{2N} = X_1(r)_N + W_N^{-r}\,X_1((-r)\bmod N)_N$$
>
> *(Nếu $x_1(n)$ là dãy thực: $X_{2a}(k)_{2N} = 2\,e^{j\frac{\pi k}{2N}}\,\text{Re}\left[e^{-j\frac{\pi k}{2N}}\,X_1\left(e^{j\frac{\pi k}{N}}\right)\right]$.)*

> **Question #2: Câu b (Tìm $X_2(k)_{2N}$ cho Hình BT 4.18b)**
>
> Tìm biểu thức $X_{2b}(k)_{2N}$ ($0 \le k \le 2N - 1$) cho tín hiệu $x_2(n)$ ghép từ bản lật $x_1(N - 1 - n)$ và $x_1(n - N)$:
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 470 115" width="470" height="115">
>   <g stroke="currentColor" fill="none" stroke-width="1.4">
>     <line x1="20" y1="84" x2="170" y2="84"/>
>     <polygon points="170,84 162,80 162,88" fill="currentColor" stroke="none"/>
>     <line x1="45" y1="98" x2="45" y2="16"/>
>     <polygon points="45,16 41,24 49,24" fill="currentColor" stroke="none"/>
>     <line x1="45" y1="36" x2="125" y2="56" stroke-dasharray="5,4" stroke-width="1.2"/>
>     <line x1="125" y1="84" x2="125" y2="56"/>
>     <line x1="210" y1="84" x2="450" y2="84"/>
>     <polygon points="450,84 442,80 442,88" fill="currentColor" stroke="none"/>
>     <line x1="235" y1="98" x2="235" y2="16"/>
>     <polygon points="235,16 231,24 239,24" fill="currentColor" stroke="none"/>
>     <line x1="235" y1="56" x2="315" y2="36" stroke-dasharray="5,4" stroke-width="1.2"/>
>     <line x1="315" y1="84" x2="315" y2="36"/>
>     <line x1="335" y1="84" x2="335" y2="36"/>
>     <line x1="335" y1="36" x2="415" y2="56" stroke-dasharray="5,4" stroke-width="1.2"/>
>     <line x1="415" y1="84" x2="415" y2="56"/>
>   </g>
>   <g fill="currentColor" stroke="none">
>     <circle cx="45" cy="36" r="2.8"/>
>     <circle cx="125" cy="56" r="2.8"/>
>     <circle cx="235" cy="56" r="2.8"/>
>     <circle cx="315" cy="36" r="2.8"/>
>     <circle cx="335" cy="36" r="2.8"/>
>     <circle cx="415" cy="56" r="2.8"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="11" text-anchor="middle">
>     <text x="68" y="25">x₁(n)</text>
>     <text x="45" y="102">0</text>
>     <text x="125" y="102">N-1</text>
>     <text x="167" y="102">n</text>
>     <text x="258" y="25">x₂(n)</text>
>     <text x="235" y="102">0</text>
>     <text x="313" y="102">N-1</text>
>     <text x="339" y="102">N</text>
>     <text x="415" y="102">2N-1</text>
>     <text x="447" y="102">n</text>
>   </g>
> </svg>

> **Answer #2: Câu b (Tìm $X_2(k)_{2N}$ cho Hình BT 4.18b)**
>
> Từ hình vẽ ta thấy $x_{2b}(n)$ chính là $x_{2a}(n)$ **dịch vòng đi $N$ mẫu**:
>
> $$x_{2b}(n) = \begin{cases} x_1(N - 1 - n) & 0 \le n \le N - 1 \\ x_1(n - N) & N \le n \le 2N - 1 \end{cases} = x_{2a}\left((n + N) \bmod 2N\right)$$
>
> Áp dụng tính chất dịch vòng của DFT $2N$ điểm (với $W_{2N}^{-kN} = e^{j\pi k} = (-1)^k$):
>
> $$X_{2b}(k)_{2N} = (-1)^k\,X_{2a}(k)_{2N} = (-1)^k\left[X_1\left(e^{j\frac{\pi k}{N}}\right) + e^{j\frac{\pi k}{N}}\,X_1\left(e^{-j\frac{\pi k}{N}}\right)\right]$$


### Dạng 3: Lấy mẫu miền tần số, chồng lấn miền thời gian và tính mẫu X(Z) bằng DFT

#### Đề bài

**Bài tập 4.15.** Cho dãy $x_1(n)$ chiều dài vô hạn có biến đổi $Z$ là $X_1(Z)$ (giả sử miền hội tụ chứa vòng tròn đơn vị), và dãy $x_2(n)$ chiều dài hữu hạn $N$ có DFT $N$ điểm là $X_2(k)_N$. Hãy xác định quan hệ giữa $x_2(n)$ và $x_1(n)$ nếu:

$$X_2(k)_N = \left.X_1(Z)\right|_{Z = e^{j\frac{2\pi}{N}k}}, \qquad k = 0, 1, \dots, N - 1$$

> **Question #1: Quan hệ chồng lấn miền thời gian khi lấy mẫu $X_1(Z)$ trên vòng tròn đơn vị**
>
> Chứng minh biểu thức biểu diễn $x_2(n)$ theo $x_1(n)$ khi $X_2(k)_N = X_1(e^{j\frac{2\pi}{N}k})$.

> **Answer #1: Quan hệ chồng lấn miền thời gian khi lấy mẫu $X_1(Z)$ trên vòng tròn đơn vị**
>
> Thay $Z = e^{j\frac{2\pi}{N}k} = W_N^{-k}$ vào định nghĩa biến đổi $Z$ của $x_1(n)$:
>
> $$X_2(k)_N = \sum_{m=-\infty}^{\infty} x_1(m)\,W_N^{km}$$
>
> Lấy biến đổi DFT ngược $N$ điểm để tìm $x_2(n)$ ($0 \le n \le N - 1$):
>
> $$x_2(n) = \frac{1}{N}\sum_{k=0}^{N-1} X_2(k)_N\,W_N^{-kn} = \sum_{m=-\infty}^{\infty} x_1(m)\left[\frac{1}{N}\sum_{k=0}^{N-1} W_N^{k(m - n)}\right]$$
>
> Theo tính trực giao (BT 4.1), tổng trong ngoặc vuông bằng $1$ khi $m - n = rN$ (tức $m = n + rN$ với $r \in \mathbb{Z}$) và bằng $0$ với các $m$ còn lại. Do đó:
>
> $$x_2(n) = \begin{cases} \displaystyle\sum_{r=-\infty}^{\infty} x_1(n + rN) & 0 \le n \le N - 1 \\ 0 & n \text{ còn lại} \end{cases}$$
>
> *(Đây là hiện tượng **chồng lấn miền thời gian** — time-domain aliasing: việc lấy mẫu tần số làm dãy thời gian được lặp tuần hoàn chu kỳ $N$ và cộng chồng lên nhau rồi trích đoạn $[0, N-1]$.)*

#### Đề bài

**Bài tập 4.16.** Cho dãy $x_1(n) = \left(\dfrac{1}{2}\right)^n u(n)$ có phổ $X_1(e^{j\omega}) = FT[x_1(n)]$, và dãy $x_2(n)$ dài $N = 10$ (khác $0$ trên $0 \le n < 10$) thỏa:

$$X_2(k)_{10} = X_1\left(e^{j\frac{2\pi}{10}k}\right), \qquad k = 0, 1, \dots, 9$$

Hãy tính $x_2(n)$.

> **Question #1: Tính $x_2(n)$ từ 10 mẫu phổ của $x_1(n) = (1/2)^n u(n)$**
>
> Áp dụng kết quả chồng lấn miền thời gian (BT 4.15) để tìm biểu thức tường minh của $x_2(n)$.

> **Answer #1: Tính $x_2(n)$ từ 10 mẫu phổ của $x_1(n) = (1/2)^n u(n)$**
>
> Áp dụng công thức BT 4.15 với $N = 10$ (chú ý $x_1(n + 10r) = 0$ khi $r < 0$ đối với $0 \le n \le 9$):
>
> $$x_2(n) = \sum_{r=0}^{\infty} x_1(n + 10r) = \sum_{r=0}^{\infty} \left(\frac{1}{2}\right)^{n + 10r} = \left(\frac{1}{2}\right)^n \sum_{r=0}^{\infty} \left(\frac{1}{2^{10}}\right)^r$$
>
> Tính tổng cấp số nhân lùi với công bội $\dfrac{1}{1024}$:
>
> $$\sum_{r=0}^{\infty} \left(\frac{1}{1024}\right)^r = \frac{1}{1 - \frac{1}{1024}} = \frac{1024}{1023}$$
>
> **Kết luận:**
>
> $$x_2(n) = \begin{cases} \dfrac{1024}{1023}\left(\dfrac{1}{2}\right)^n & 0 \le n \le 9 \\ 0 & n \text{ còn lại} \end{cases}$$

#### Đề bài

**Bài tập 4.20.** Cho dãy $x(n)$ chiều dài hữu hạn $N$ (khác $0$ trên $0 \le n \le N - 1$). Cần tính $M$ mẫu trên vòng tròn đơn vị:

$$\left.X(Z)\right|_{Z = e^{j\frac{2\pi}{M}k}}, \qquad k = 0, 1, \dots, M - 1$$

nhờ DFT $M$ điểm của một dãy $x_1(n)$ tạo từ $x(n)$, biết $N > M$ và $\dfrac{N}{M} = L$ là số nguyên dương. Hãy xác định thủ tục tính $x_1(n)$.

> **Question #1: Thủ tục tạo $x_1(n)$ dài $M$ khi $N = LM$**
>
> Xác định công thức và các bước tạo $x_1(n)$ từ $x(n)$ để $DFT_M[x_1(n)] = X(e^{j\frac{2\pi}{M}k})$.

> **Answer #1: Thủ tục tạo $x_1(n)$ dài $M$ khi $N = LM$**
>
> Áp dụng công thức chồng lấn miền thời gian (BT 4.15) với chu kỳ $M$. Vì $x(n)$ chỉ khác $0$ trên $[0, LM - 1]$, tổng vô hạn thu gọn về đúng $L$ đoạn:
>
> $$x_1(n) = \sum_{r=0}^{L-1} x(n + rM), \qquad 0 \le n \le M - 1$$
>
> **Thủ tục thực hiện:**
>
> 1. Chia dãy $x(n)$ dài $N = LM$ thành $L$ đoạn con liên tiếp, mỗi đoạn dài đúng $M$ mẫu.
> 2. Xếp chồng $L$ đoạn này lên nhau và cộng từng phần tử cùng vị trí $n \in [0, M-1]$ để được dãy $x_1(n)$ dài $M$ mẫu.
> 3. Thực hiện DFT $M$ điểm trên $x_1(n)$ sẽ thu được đúng $X_1(k)_M = \left.X(Z)\right|_{Z = e^{j\frac{2\pi}{M}k}}$.

#### Đề bài

**Bài tập 4.21.** Cho tín hiệu rời rạc $x(n)$ chiều dài $N$ ($L[x(n)] = [0, N-1]$). Ta muốn tính $M$ mẫu của $X(Z)$ trên vòng tròn đơn vị ($M < N$) bằng DFT $M$ điểm. Hãy xác định thủ tục tổng quát (khi $N$ không nhất thiết chia hết cho $M$).

> **Question #1: Thủ tục tính $M$ mẫu của $X(Z)$ bằng DFT $M$ điểm khi $M < N$ bất kỳ**
>
> Nêu các bước tổng quát (đệm $0$, gập đoạn, tính DFT $M$ điểm) khi $M < N$ và $M$ không nhất thiết là ước của $N$.

> **Answer #1: Thủ tục tính $M$ mẫu của $X(Z)$ bằng DFT $M$ điểm khi $M < N$ bất kỳ**
>
> Thủ tục tổng quát hóa từ BT 4.20:
>
> 1. Chọn số nguyên nhỏ nhất $L = \left\lceil \dfrac{N}{M} \right\rceil$ sao cho $LM \ge N$.
> 2. **Đệm thêm $LM - N$ mẫu $0$** vào cuối dãy $x(n)$ để thu được dãy mới $x_p(n)$ có chiều dài đúng $LM$ mẫu (tức $x_p(n) = x(n)$ với $0 \le n \le N - 1$, và $x_p(n) = 0$ với $N \le n \le LM - 1$).
> 3. Chia $x_p(n)$ thành $L$ đoạn liên tiếp dài $M$ và cộng chồng theo từng chỉ số:
>
> $$x_1(n) = \sum_{r=0}^{L-1} x_p(n + rM), \qquad 0 \le n \le M - 1$$
>
> 4. Tính DFT $M$ điểm của $x_1(n)$: kết quả là $X_1(k)_M = \left.X(Z)\right|_{Z = e^{j\frac{2\pi}{M}k}}$ với $k = 0, 1, \dots, M - 1$.


### Dạng 4: Tích chập vòng, tích chập tuyến tính và tích chập phân đoạn nhanh

#### Đề bài

**Bài tập 4.17.** Cho hai dãy hữu hạn $x_1(n)$ (khác $0$ trên $0 \le n \le N_1 - 1$) và $x_2(n)$ (khác $0$ trên $0 \le n \le N_2 - 1$) với $N_1 < N_2$. Thực hiện tích chập tuyến tính $x_3(n) = x_1(n) * x_2(n)$ và tích chập vòng chiều dài $N_2$:

$$x_3(n)_{N_2} = x_1(n)_{N_1} (*)_{N_2} x_2(n)_{N_2}$$

Hãy xác định số mẫu mà tích chập tuyến tính trùng với tích chập vòng.

> **Question #1: Số mẫu không bị chồng lấn giữa tích chập tuyến tính và tích chập vòng $N_2$ điểm**
>
> Xác định miền chỉ số $n$ và số lượng mẫu mà $x_3(n)_{N_2} = x_3(n)$ khi $N_1 < N_2$.

> **Answer #1: Số mẫu không bị chồng lấn giữa tích chập tuyến tính và tích chập vòng $N_2$ điểm**
>
> Tích chập tuyến tính $x_3(n) = x_1(n) * x_2(n)$ có chiều dài $L = N_1 + N_2 - 1$ (khác $0$ trên $[0,\; N_1 + N_2 - 2]$).
>
> Theo quan hệ chồng lấn miền thời gian (BT 4.15), tích chập vòng $N_2$ điểm bằng tổng gập chu kỳ $N_2$ của $x_3(n)$:
>
> $$x_3(n)_{N_2} = x_3(n) + x_3(n + N_2), \qquad 0 \le n \le N_2 - 1$$
>
> Phần đuôi $x_3(m)$ với $N_2 \le m \le N_1 + N_2 - 2$ (có đúng **$N_1 - 1$ mẫu**) bị gập vòng về cộng vào **$N_1 - 1$ mẫu đầu tiên** ($0 \le n \le N_1 - 2$).
>
> Do đó, các mẫu không bị chồng lấn nằm trong đoạn:
>
> $$N_1 - 1 \le n \le N_2 - 1$$
>
> **Kết luận:** Số mẫu mà tích chập tuyến tính trùng hoàn toàn với tích chập vòng $N_2$ điểm là:
>
> $$N_2 - (N_1 - 1) = N_2 - N_1 + 1$$
>
> *(Chính là nguyên lý giữ lại các mẫu đúng ở phương pháp Overlap-Save!)*

#### Đề bài

**Bài tập 4.19.** Hãy tính tích chập phân đoạn của hai dãy $x(n)$ (dài $28$ mẫu, $n = 0 \dots 27$) và $h(n) = \{1, 1, 1\}$ ($M = 3$, $n = 0, 1, 2$) cho trên Hình BT 4.19 dưới đây:

<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 540 165" width="540" height="165">
  <g stroke="currentColor" fill="none" stroke-width="1.3">
    <line x1="20" y1="62" x2="520" y2="62"/>
    <polygon points="520,62 512,58 512,66" fill="currentColor" stroke="none"/>
    <line x1="48" y1="74" x2="48" y2="12"/>
    <polygon points="48,12 44,19 52,19" fill="currentColor" stroke="none"/>
    <line x1="48" y1="62" x2="48" y2="30"/>
    <line x1="64" y1="62" x2="64" y2="30"/>
    <line x1="80" y1="62" x2="80" y2="30"/>
    <line x1="96" y1="62" x2="96" y2="30"/>
    <line x1="144" y1="62" x2="144" y2="30"/>
    <line x1="160" y1="62" x2="160" y2="30"/>
    <line x1="192" y1="62" x2="192" y2="30"/>
    <line x1="208" y1="62" x2="208" y2="30"/>
    <line x1="240" y1="62" x2="240" y2="30"/>
    <line x1="256" y1="62" x2="256" y2="30"/>
    <line x1="272" y1="62" x2="272" y2="30"/>
    <line x1="288" y1="62" x2="288" y2="30"/>
    <line x1="304" y1="62" x2="304" y2="30"/>
    <line x1="320" y1="62" x2="320" y2="30"/>
    <line x1="352" y1="62" x2="352" y2="30"/>
    <line x1="368" y1="62" x2="368" y2="30"/>
    <line x1="400" y1="62" x2="400" y2="30"/>
    <line x1="416" y1="62" x2="416" y2="30"/>
    <line x1="432" y1="62" x2="432" y2="30"/>
    <line x1="448" y1="62" x2="448" y2="30"/>
    <line x1="464" y1="62" x2="464" y2="30"/>
    <line x1="480" y1="62" x2="480" y2="30"/>
    <line x1="20" y1="142" x2="520" y2="142"/>
    <polygon points="520,142 512,138 512,146" fill="currentColor" stroke="none"/>
    <line x1="48" y1="154" x2="48" y2="92"/>
    <polygon points="48,92 44,99 52,99" fill="currentColor" stroke="none"/>
    <line x1="48" y1="142" x2="48" y2="110"/>
    <line x1="64" y1="142" x2="64" y2="110"/>
    <line x1="80" y1="142" x2="80" y2="110"/>
  </g>
  <g fill="currentColor" stroke="none">
    <circle cx="48" cy="30" r="2.3"/><circle cx="64" cy="30" r="2.3"/>
    <circle cx="80" cy="30" r="2.3"/><circle cx="96" cy="30" r="2.3"/>
    <circle cx="112" cy="62" r="2"/><circle cx="128" cy="62" r="2"/>
    <circle cx="144" cy="30" r="2.3"/><circle cx="160" cy="30" r="2.3"/>
    <circle cx="176" cy="62" r="2"/>
    <circle cx="192" cy="30" r="2.3"/><circle cx="208" cy="30" r="2.3"/>
    <circle cx="224" cy="62" r="2"/>
    <circle cx="240" cy="30" r="2.3"/><circle cx="256" cy="30" r="2.3"/>
    <circle cx="272" cy="30" r="2.3"/><circle cx="288" cy="30" r="2.3"/>
    <circle cx="304" cy="30" r="2.3"/><circle cx="320" cy="30" r="2.3"/>
    <circle cx="336" cy="62" r="2"/>
    <circle cx="352" cy="30" r="2.3"/><circle cx="368" cy="30" r="2.3"/>
    <circle cx="384" cy="62" r="2"/>
    <circle cx="400" cy="30" r="2.3"/><circle cx="416" cy="30" r="2.3"/>
    <circle cx="432" cy="30" r="2.3"/><circle cx="448" cy="30" r="2.3"/>
    <circle cx="464" cy="30" r="2.3"/><circle cx="480" cy="30" r="2.3"/>
    <circle cx="48" cy="110" r="2.3"/><circle cx="64" cy="110" r="2.3"/>
    <circle cx="80" cy="110" r="2.3"/><circle cx="96" cy="142" r="2"/>
  </g>
  <g fill="currentColor" font-family="sans-serif" font-size="10.5">
    <text x="58" y="21">x(n)</text>
    <text x="36" y="34">1</text>
    <text x="45" y="76">0</text>
    <text x="155" y="76">7</text>
    <text x="266" y="76">14</text>
    <text x="378" y="76">21</text>
    <text x="475" y="76">27</text>
    <text x="515" y="76">n</text>
    <text x="58" y="101">h(n)</text>
    <text x="36" y="114">1</text>
    <text x="45" y="156">0</text>
    <text x="77" y="156">2</text>
    <text x="515" y="156">n</text>
  </g>
</svg>

- a) Dùng phương pháp **cộng xếp chồng** (Overlap-Add).
- b) Dùng phương pháp **đặt kề nhau** (Overlap-Save).

> **Question #1: Câu a (Phương pháp cộng xếp chồng – Overlap-Add)**
>
> Chia $x(n)$ thành các đoạn không giao nhau dài $L = 7$ (chập dài $N = L + M - 1 = 9$), tính từng tích chập đoạn và cộng chồng để thu được $y(n)$.

> **Answer #1: Câu a (Phương pháp cộng xếp chồng – Overlap-Add)**
>
> Đọc dãy $x(n)$ ($n = 0 \dots 27$, dài $28$):
>
> `1,1,1,1, 0,0, 1,1, 0, 1,1, 0, 1,1,1,1,1,1, 0, 1,1, 0, 1,1,1,1,1,1`
>
> Chọn $L = 7$ (vừa khít $4$ đoạn không giao nhau), chiều dài chập mỗi đoạn là $N = L + M - 1 = 7 + 3 - 1 = 9$ (chồng lấn $M - 1 = 2$ mẫu giữa hai đoạn kế tiếp):
>
> - **Đoạn 0 ($n = 0 \dots 6$):** $x_0 = \{1,1,1,1,0,0,1\} \implies y_0 = \{1,2,3,3,2,1,1,\;\mathbf{1,1}\}$
> - **Đoạn 1 ($n = 7 \dots 13$):** $x_1 = \{1,0,1,1,0,1,1\} \implies y_1 = \{\mathbf{1,1},\;2,2,2,2,2,\;\mathbf{2,1}\}$
> - **Đoạn 2 ($n = 14 \dots 20$):** $x_2 = \{1,1,1,1,0,1,1\} \implies y_2 = \{\mathbf{1,2},\;3,3,2,2,2,\;\mathbf{2,1}\}$
> - **Đoạn 3 ($n = 21 \dots 27$):** $x_3 = \{0,1,1,1,1,1,1\} \implies y_3 = \{\mathbf{0,1},\;2,3,3,3,3,2,1\}$
>
> Sơ đồ cộng xếp chồng (chồng $2$ mẫu cuối mỗi khối với $2$ mẫu đầu khối sau):
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 500 118" width="500" height="118">
>   <g stroke="currentColor" fill="none" stroke-width="1.3">
>     <rect x="20" y="14" width="128" height="18"/>
>     <rect x="116" y="38" width="128" height="18"/>
>     <rect x="212" y="62" width="128" height="18"/>
>     <rect x="308" y="86" width="128" height="18"/>
>     <line x1="116" y1="14" x2="116" y2="32" stroke-dasharray="3,2"/>
>     <line x1="148" y1="38" x2="148" y2="56" stroke-dasharray="3,2"/>
>     <line x1="212" y1="38" x2="212" y2="56" stroke-dasharray="3,2"/>
>     <line x1="244" y1="62" x2="244" y2="80" stroke-dasharray="3,2"/>
>     <line x1="308" y1="62" x2="308" y2="80" stroke-dasharray="3,2"/>
>     <line x1="340" y1="86" x2="340" y2="104" stroke-dasharray="3,2"/>
>     <rect x="116" y="14" width="32" height="42" fill="currentColor" fill-opacity="0.12" stroke="none"/>
>     <rect x="212" y="38" width="32" height="42" fill="currentColor" fill-opacity="0.12" stroke="none"/>
>     <rect x="308" y="62" width="32" height="42" fill="currentColor" fill-opacity="0.12" stroke="none"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="10.5">
>     <text x="26" y="27">y₀ (n = 0..8)</text>
>     <text x="155" y="51">y₁ (n = 7..15)</text>
>     <text x="251" y="75">y₂ (n = 14..22)</text>
>     <text x="347" y="99">y₃ (n = 21..29)</text>
>     <text x="444" y="51">+2 mẫu</text>
>     <text x="444" y="65">chồng lấn</text>
>   </g>
> </svg>
>
> Cộng ba vùng chồng lấn:
>
> - $n = 7, 8$: $\{1, 1\} + \{1, 1\} = \{2, 2\}$
> - $n = 14, 15$: $\{2, 1\} + \{1, 2\} = \{3, 3\}$
> - $n = 21, 22$: $\{2, 1\} + \{0, 1\} = \{2, 2\}$
>
> **Kết quả $y(n)$ ($n = 0 \dots 29$, dài $30$ mẫu):**
>
> $$y(n) = \{1,2,3,3,2,1,1,\; 2,2,2,2,2,2,2,\; 3,3,3,3,2,2,2,\; 2,2,2,3,3,3,3,2,1\}$$

> **Question #2: Câu b (Phương pháp đặt kề nhau – Overlap-Save)**
>
> Chọn chiều dài chập vòng $N = 9$ (mỗi khối đầu ra giữ $L = N - M + 1 = 7$ mẫu đúng, chồng đầu vào $M - 1 = 2$ mẫu), thực hiện phương pháp Overlap-Save để tìm $y(n)$.

> **Answer #2: Câu b (Phương pháp đặt kề nhau – Overlap-Save)**
>
> Với $M = 3$ và $N = 9$, ta đệm $M - 1 = 2$ mẫu $0$ vào đầu $x(n)$ và lấy các khối dài $9$ mẫu chồng lấn nhau $2$ mẫu. Thực hiện chập vòng $9$ điểm với $h_9 = \{1,1,1,0,0,0,0,0,0\}$, sau đó **bỏ $2$ mẫu đầu bị chồng lấn** và giữ $7$ mẫu cuối:
>
> - **Khối 0:** $\{0,0,1,1,1,1,0,0,1\} \to$ chập vòng $\{1,1,\;\mathbf{1,2,3,3,2,1,1}\}$ → giữ $n = 0 \dots 6$
> - **Khối 1:** $\{0,1,1,0,1,1,0,1,1\} \to$ chập vòng $\{2,2,\;\mathbf{2,2,2,2,2,2,2}\}$ → giữ $n = 7 \dots 13$
> - **Khối 2:** $\{1,1,1,1,1,1,0,1,1\} \to$ chập vòng $\{3,3,\;\mathbf{3,3,3,3,2,2,2}\}$ → giữ $n = 14 \dots 20$
> - **Khối 3:** $\{1,1,0,1,1,1,1,1,1\} \to$ chập vòng $\{3,3,\;\mathbf{2,2,2,3,3,3,3}\}$ → giữ $n = 21 \dots 27$
> - **Khối 4 (đuôi):** $\{1,1,0,0,0,0,0,0,0\} \to$ chập vòng $\{1,2,\;\mathbf{2,1},0,0,0,0,0\}$ → giữ $n = 28, 29$
>
> Sơ đồ đặt kề nhau (bỏ $2$ mẫu đầu tô mờ ở mỗi khối, ghép liền $7$ mẫu đúng):
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 500 100" width="500" height="100">
>   <g stroke="currentColor" fill="none" stroke-width="1.3">
>     <rect x="20" y="18" width="24" height="22" fill="currentColor" fill-opacity="0.18"/>
>     <rect x="44" y="18" width="76" height="22"/>
>     <rect x="96" y="48" width="24" height="22" fill="currentColor" fill-opacity="0.18"/>
>     <rect x="120" y="48" width="76" height="22"/>
>     <rect x="172" y="18" width="24" height="22" fill="currentColor" fill-opacity="0.18"/>
>     <rect x="196" y="18" width="76" height="22"/>
>     <rect x="248" y="48" width="24" height="22" fill="currentColor" fill-opacity="0.18"/>
>     <rect x="272" y="48" width="76" height="22"/>
>     <rect x="324" y="18" width="24" height="22" fill="currentColor" fill-opacity="0.18"/>
>     <rect x="348" y="18" width="26" height="22"/>
>     <line x1="44" y1="84" x2="374" y2="84" stroke-width="1.6"/>
>     <line x1="44" y1="80" x2="44" y2="88"/>
>     <line x1="120" y1="80" x2="120" y2="88"/>
>     <line x1="196" y1="80" x2="196" y2="88"/>
>     <line x1="272" y1="80" x2="272" y2="88"/>
>     <line x1="348" y1="80" x2="348" y2="88"/>
>     <line x1="374" y1="80" x2="374" y2="88"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="10.5" text-anchor="middle">
>     <text x="82" y="33">y₀ (0..6)</text>
>     <text x="158" y="63">y₁ (7..13)</text>
>     <text x="234" y="33">y₂ (14..20)</text>
>     <text x="310" y="63">y₃ (21..27)</text>
>     <text x="361" y="33">28,29</text>
>     <text x="440" y="38">vùng mờ:</text>
>     <text x="440" y="52">bỏ 2 mẫu đầu</text>
>     <text x="209" y="96">Ghép kề liên tiếp → y(n) đầy đủ (n = 0..29)</text>
>   </g>
> </svg>
>
> **Kết quả trùng khít câu a:**
>
> $$y(n) = \{1,2,3,3,2,1,1,\; 2,2,2,2,2,2,2,\; 3,3,3,3,2,2,2,\; 2,2,2,3,3,3,3,2,1\}$$

#### Đề bài

**Bài tập 4.22 (sách in nhầm 4.42).** Hãy tính hai phép chập sau đây:

- Tích chập tuyến tính: $x_3(n) = x_1(n) * x_2(n)$
- Tích chập vòng $6$ điểm: $x_3(n)_6 = x_1(n)_6 (*)_6 x_2(n)_6$

với $x_1(n) = u(n) - u(n - 5)$ và $x_2(n) = \delta(n) + \delta(n + 1) + \delta(n + 2)$.

> **Question #1: Tích chập tuyến tính $x_3(n) = x_1(n) * x_2(n)$**
>
> Tính $x_3(n) = x_1(n) * x_2(n)$ và nêu rõ miền chỉ số khác $0$.

> **Answer #1: Tích chập tuyến tính $x_3(n) = x_1(n) * x_2(n)$**
>
> Ta có $x_1(n) = \text{rect}_5(n)$ (bằng $1$ trên $[0, 4]$) và $x_2(n) = \delta(n) + \delta(n + 1) + \delta(n + 2)$.
>
> Áp dụng tính chất dịch của tích chập:
>
> $$x_3(n) = x_1(n) + x_1(n + 1) + x_1(n + 2)$$
>
> Lập bảng trên đoạn $[-2, 4]$:
>
> | $n$ | $-2$ | $-1$ | $0$ | $1$ | $2$ | $3$ | $4$ |
> |---|---|---|---|---|---|---|---|
> | $x_1(n)$ | $0$ | $0$ | $1$ | $1$ | $1$ | $1$ | $1$ |
> | $x_1(n+1)$ | $0$ | $1$ | $1$ | $1$ | $1$ | $1$ | $0$ |
> | $x_1(n+2)$ | $1$ | $1$ | $1$ | $1$ | $1$ | $0$ | $0$ |
> | $x_3(n)$ | $1$ | $2$ | $3$ | $3$ | $3$ | $2$ | $1$ |
>
> Vậy $x_3(n) = \{1, 2, 3, 3, 3, 2, 1\}$ tại $n = -2, -1, 0, 1, 2, 3, 4$ (và bằng $0$ với $n$ còn lại).

> **Question #2: Tích chập vòng 6 điểm $x_3(n)_6 = x_1(n)_6 (*)_6 x_2(n)_6$**
>
> Tính tích chập vòng $6$ điểm $x_3(n)_6$ trên $n = 0, 1, 2, 3, 4, 5$.

> **Answer #2: Tích chập vòng 6 điểm $x_3(n)_6 = x_1(n)_6 (*)_6 x_2(n)_6$**
>
> **Cách 1 (gập chu kỳ $N = 6$ từ tích chập tuyến tính $x_3(n)$):**
>
> $$x_3(n)_6 = \sum_{r=-\infty}^{\infty} x_3(n + 6r), \qquad 0 \le n \le 5$$
>
> Vì $x_3(n)$ khác $0$ trên $[-2, 4]$, chỉ có hai mẫu âm gập vòng về đoạn $[0, 5]$:
>
> - Mẫu $n = -2$ gập về $-2 + 6 = 4$: $x_3(4)_6 = x_3(4) + x_3(-2) = 1 + 1 = 2$.
> - Mẫu $n = -1$ gập về $-1 + 6 = 5$: $x_3(5)_6 = x_3(5) + x_3(-1) = 0 + 2 = 2$.
> - Các mẫu $n = 0, 1, 2, 3$ giữ nguyên: $3, 3, 3, 2$.
>
> **Cách 2 (kiểm chứng trực tiếp):** quy về $[0, 5]$ được $x_1(n)_6 = \{1,1,1,1,1,0\}$ và $x_2(n)_6 = \{1,0,0,0,1,1\}$ ($n = -2 \mapsto 4, -1 \mapsto 5$). Chập vòng $6$ điểm cho cùng kết quả.
>
> **Kết luận:**
>
> $$x_3(n)_6 = \{3, 3, 3, 2, 2, 2\} \qquad (n = 0, 1, 2, 3, 4, 5)$$
