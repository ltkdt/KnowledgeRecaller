# Xử lý tín hiệu số

## Chương 5: Tổng hợp các bộ lọc số có đáp ứng xung chiều dài hữu hạn (FIR)

### Dạng 1: Điều kiện pha tuyến tính, 4 loại bộ lọc FIR và vị trí điểm không

#### Đề bài

**Bài tập 5-1.** Hãy kiểm tra họ nghiệm $\alpha = \dfrac{N - 1}{2}$ và $h(n) = h(N - 1 - n)$ thỏa mãn phương trình:

$$\sum_{n=0}^{N-1} h(n)\sin\left[(\alpha - n)\omega\right] = 0 \qquad (\forall\omega)$$

> **Question #1: Kiểm tra họ nghiệm đối xứng cho điều kiện pha tuyến tính**
>
> Chứng minh rằng $\alpha = \frac{N-1}{2}$ và $h(n) = h(N-1-n)$ là nghiệm của phương trình $\sum_{n=0}^{N-1} h(n)\sin[(\alpha - n)\omega] = 0$ với mọi $\omega$.

> **Answer #1: Kiểm tra họ nghiệm đối xứng cho điều kiện pha tuyến tính**
>
> Gọi $S = \sum_{n=0}^{N-1} h(n)\sin[(\alpha - n)\omega]$. Đổi biến $m = N - 1 - n$ (suy ra $n = N - 1 - m$; khi $n$ chạy từ $0$ đến $N-1$ thì $m$ chạy từ $N-1$ về $0$).
>
> Thay $\alpha = \dfrac{N-1}{2}$ vào đối số hàm sin:
>
> $$\alpha - n = \frac{N - 1}{2} - (N - 1 - m) = m - \frac{N - 1}{2} = -(\alpha - m)$$
>
> Dùng tính lẻ $\sin(-u) = -\sin u$ và tính đối xứng $h(N - 1 - m) = h(m)$:
>
> $$S = \sum_{m=0}^{N-1} h(N - 1 - m)\sin\left[-(\alpha - m)\omega\right] = -\sum_{m=0}^{N-1} h(m)\sin\left[(\alpha - m)\omega\right] = -S$$
>
> Suy ra $2S = 0 \implies S = 0$ với mọi $\omega$. Họ nghiệm đã được kiểm chứng.

#### Đề bài

**Bài tập 5-2.** Hãy chứng minh phương trình (5.3.2.8) từ điều kiện pha tuyến tính tổng quát $H(e^{j\omega}) = A(e^{j\omega})\,e^{j(\beta - \alpha\omega)}$:

$$\sum_{n=0}^{N-1} h(n)\sin\left[\beta + (n - \alpha)\omega\right] = 0$$

> **Question #1: Chứng minh điều kiện pha tuyến tính tổng quát $\sum h(n)\sin[\beta + (n - \alpha)\omega] = 0$**
>
> Trình bày các bước suy ra phương trình $\sum_{n=0}^{N-1} h(n)\sin[\beta + (n - \alpha)\omega] = 0$ (với $h(n)$ và $A(e^{j\omega})$ thực).

> **Answer #1: Chứng minh điều kiện pha tuyến tính tổng quát $\sum h(n)\sin[\beta + (n - \alpha)\omega] = 0$**
>
> Với bộ lọc FIR chiều dài $N$, đáp ứng tần số là:
>
> $$H(e^{j\omega}) = \sum_{n=0}^{N-1} h(n)\,e^{-j\omega n} = A(e^{j\omega})\,e^{j(\beta - \alpha\omega)}$$
>
> Nhân hai vế với $e^{-j(\beta - \alpha\omega)}$ để cô lập hàm biên độ thực $A(e^{j\omega})$:
>
> $$A(e^{j\omega}) = \sum_{n=0}^{N-1} h(n)\,e^{-j\left[\beta + (n - \alpha)\omega\right]}$$
>
> Áp dụng công thức Euler:
>
> $$A(e^{j\omega}) = \sum_{n=0}^{N-1} h(n)\cos\left[\beta + (n - \alpha)\omega\right] - j\sum_{n=0}^{N-1} h(n)\sin\left[\beta + (n - \alpha)\omega\right]$$
>
> Vì $A(e^{j\omega})$ và $h(n)$ đều thực nên phần ảo phải bằng $0$ với mọi $\omega$:
>
> $$\sum_{n=0}^{N-1} h(n)\sin\left[\beta + (n - \alpha)\omega\right] = 0$$

#### Đề bài

**Bài tập 5-3.** Hãy chứng minh biểu thức (5.4.1.1) đối với bộ lọc số **FIR loại 1** ($N$ lẻ, $h(n)$ đối xứng):

$$H(e^{j\omega}) = \left[\sum_{n=0}^{\frac{N-1}{2}} a(n)\cos(\omega n)\right] e^{-j\omega\frac{N-1}{2}}$$

> **Question #1: Chứng minh công thức đáp ứng tần số FIR loại 1**
>
> Chứng minh $H(e^{j\omega}) = \left[\sum_{n=0}^{\frac{N-1}{2}} a(n)\cos(\omega n)\right] e^{-j\omega\frac{N-1}{2}}$ và nêu biểu thức hệ số $a(n)$ theo $h(n)$.

> **Answer #1: Chứng minh công thức đáp ứng tần số FIR loại 1**
>
> Đặt $M = \dfrac{N - 1}{2}$ (nguyên vì $N$ lẻ). Tách đáp ứng tần số thành mẫu tâm $n = M$ và các cặp đối xứng $(M - k,\; M + k)$ với $k = 1 \dots M$:
>
> $$H(e^{j\omega}) = \sum_{n=0}^{N-1} h(n)\,e^{-j\omega n} = h(M)\,e^{-j\omega M} + \sum_{k=1}^{M}\left[h(M - k)\,e^{-j\omega(M - k)} + h(M + k)\,e^{-j\omega(M + k)}\right]$$
>
> Vì $h(M + k) = h(M - k)$, đặt $e^{-j\omega M}$ ra ngoài:
>
> $$H(e^{j\omega}) = e^{-j\omega M}\left[h(M) + \sum_{k=1}^{M} h(M - k)\left(e^{j\omega k} + e^{-j\omega k}\right)\right] = e^{-j\omega M}\left[h(M) + \sum_{k=1}^{M} 2h(M - k)\cos(\omega k)\right]$$
>
> Đặt $a(0) = h\left(\frac{N-1}{2}\right)$ và $a(n) = 2h\left(\frac{N-1}{2} - n\right)$ với $1 \le n \le \frac{N-1}{2}$, ta thu được:
>
> $$H(e^{j\omega}) = \left[\sum_{n=0}^{\frac{N-1}{2}} a(n)\cos(\omega n)\right] e^{-j\omega\frac{N-1}{2}}$$

#### Đề bài

**Bài tập 5-4.** Hãy chứng minh biểu thức (5.4.2.1) đối với bộ lọc số **FIR loại 2** ($N$ chẵn, $h(n)$ đối xứng) *(lưu ý lỗi in trong sách: cận dưới của tổng in nhầm $n = 0$ thay vì $n = 1$)*:

$$H(e^{j\omega}) = \left\{\sum_{n=1}^{\frac{N}{2}} b(n)\cos\left[\omega\left(n - \frac{1}{2}\right)\right]\right\} e^{-j\omega\frac{N-1}{2}}$$

> **Question #1: Chứng minh công thức đáp ứng tần số FIR loại 2**
>
> Chứng minh biểu thức $H(e^{j\omega})$ của bộ lọc FIR loại 2 và nêu công thức hệ số $b(n)$ theo $h(n)$.

> **Answer #1: Chứng minh công thức đáp ứng tần số FIR loại 2**
>
> Đặt $K = \dfrac{N}{2}$ (nguyên vì $N$ chẵn) và $\alpha = \dfrac{N - 1}{2} = K - \dfrac{1}{2}$. Do không có mẫu tâm nguyên, ta ghép các cặp $(K - n,\; K - 1 + n)$ với $n = 1 \dots K$ (có $h(K - 1 + n) = h(K - n)$):
>
> $$H(e^{j\omega}) = \sum_{n=1}^{K} h(K - n)\left[e^{-j\omega(K - n)} + e^{-j\omega(K - 1 + n)}\right]$$
>
> Đặt nhân tử $e^{-j\omega\left(K - \frac{1}{2}\right)} = e^{-j\omega\frac{N-1}{2}}$ ra ngoài:
>
> $$H(e^{j\omega}) = e^{-j\omega\frac{N-1}{2}}\sum_{n=1}^{K} h(K - n)\left[e^{j\omega\left(n - \frac{1}{2}\right)} + e^{-j\omega\left(n - \frac{1}{2}\right)}\right]$$
>
> Đặt $b(n) = 2h\left(\dfrac{N}{2} - n\right)$ với $1 \le n \le \dfrac{N}{2}$:
>
> $$H(e^{j\omega}) = \left\{\sum_{n=1}^{\frac{N}{2}} b(n)\cos\left[\omega\left(n - \frac{1}{2}\right)\right]\right\} e^{-j\omega\frac{N-1}{2}}$$

#### Đề bài

**Bài tập 5-5.** Hãy chứng minh biểu thức (5.4.3.1) đối với bộ lọc số **FIR loại 3** ($N$ lẻ, $h(n)$ phản đối xứng):

$$H(e^{j\omega}) = \left[\sum_{n=1}^{\frac{N-1}{2}} c(n)\sin(\omega n)\right] e^{j\left(\frac{\pi}{2} - \frac{N-1}{2}\omega\right)}$$

> **Question #1: Chứng minh công thức đáp ứng tần số FIR loại 3**
>
> Chứng minh biểu thức $H(e^{j\omega})$ của bộ lọc FIR loại 3 và nêu công thức hệ số $c(n)$ theo $h(n)$.

> **Answer #1: Chứng minh công thức đáp ứng tần số FIR loại 3**
>
> Đặt $M = \dfrac{N - 1}{2}$. Vì $h(n)$ phản đối xứng ($h(N - 1 - n) = -h(n)$), tại mẫu tâm $n = M$ có $h(M) = -h(M) \implies h(M) = 0$.
>
> Ghép từng cặp $(M - n,\; M + n)$ với $n = 1 \dots M$ và dùng $h(M + n) = -h(M - n)$:
>
> $$H(e^{j\omega}) = e^{-j\omega M}\sum_{n=1}^{M} h(M - n)\left(e^{j\omega n} - e^{-j\omega n}\right) = e^{-j\omega M}\sum_{n=1}^{M} 2j\,h(M - n)\sin(\omega n)$$
>
> Thay $j = e^{j\frac{\pi}{2}}$ và đặt $c(n) = 2h\left(\dfrac{N - 1}{2} - n\right)$ ($1 \le n \le \dfrac{N - 1}{2}$):
>
> $$H(e^{j\omega}) = \left[\sum_{n=1}^{\frac{N-1}{2}} c(n)\sin(\omega n)\right] e^{j\left(\frac{\pi}{2} - \frac{N-1}{2}\omega\right)}$$

#### Đề bài

**Bài tập 5-6.** Hãy chứng minh biểu thức (5.4.4.1) đối với bộ lọc số **FIR loại 4** ($N$ chẵn, $h(n)$ phản đối xứng) *(lưu ý lỗi in trong sách: cận trên của tổng in nhầm $\frac{N}{2} - 1$ thay vì $\frac{N}{2}$)*:

$$H(e^{j\omega}) = \left\{\sum_{n=1}^{\frac{N}{2}} d(n)\sin\left[\omega\left(n - \frac{1}{2}\right)\right]\right\} e^{j\left(\frac{\pi}{2} - \frac{N-1}{2}\omega\right)}$$

> **Question #1: Chứng minh công thức đáp ứng tần số FIR loại 4**
>
> Chứng minh biểu thức $H(e^{j\omega})$ của bộ lọc FIR loại 4 và nêu công thức hệ số $d(n)$ theo $h(n)$.

> **Answer #1: Chứng minh công thức đáp ứng tần số FIR loại 4**
>
> Đặt $K = \dfrac{N}{2}$. Ghép từng cặp $(K - n,\; K - 1 + n)$ với $n = 1 \dots K$ và dùng $h(K - 1 + n) = -h(K - n)$:
>
> $$H(e^{j\omega}) = \sum_{n=1}^{K} h(K - n)\left[e^{-j\omega(K - n)} - e^{-j\omega(K - 1 + n)}\right]$$
>
> Đặt $e^{-j\omega\frac{N-1}{2}}$ ra ngoài rồi dùng $e^{ju} - e^{-ju} = 2j\sin u = 2e^{j\frac{\pi}{2}}\sin u$:
>
> $$H(e^{j\omega}) = e^{j\left(\frac{\pi}{2} - \frac{N-1}{2}\omega\right)}\sum_{n=1}^{K} 2h(K - n)\sin\left[\omega\left(n - \frac{1}{2}\right)\right]$$
>
> Đặt $d(n) = 2h\left(\dfrac{N}{2} - n\right)$ ($1 \le n \le \dfrac{N}{2}$), ta được biểu thức cần chứng minh.

#### Đề bài

**Bài tập 5-7.** Cho $h(n)$ đối xứng, $N = 7$ (gốc $n = 0$ tại phần tử đầu):

$$h(n) = \left\{-\frac{1}{2},\; 0,\; 1,\; 5,\; 1,\; 0,\; -\frac{1}{2}\right\}$$

Hãy biểu diễn $h(n)$ bằng đồ thị và tìm $A(e^{j\omega})$.

> **Question #1: Đồ thị và hàm biên độ thực $A(e^{j\omega})$ (FIR loại 1, $N = 7$)**
>
> Vẽ đồ thị $h(n)$ và tính hàm biên độ thực $A(e^{j\omega})$.

> **Answer #1: Đồ thị và hàm biên độ thực $A(e^{j\omega})$ (FIR loại 1, $N = 7$)**
>
> Đây là bộ lọc **FIR loại 1** ($N = 7$ lẻ, đối xứng quanh $n = 3$).
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 380 140" width="380" height="140">
>   <g stroke="currentColor" fill="none" stroke-width="1.4">
>     <line x1="25" y1="104" x2="355" y2="104"/>
>     <polygon points="355,104 347,100 347,108" fill="currentColor" stroke="none"/>
>     <line x1="65" y1="128" x2="65" y2="12"/>
>     <polygon points="65,12 61,20 69,20" fill="currentColor" stroke="none"/>
>     <line x1="65" y1="104" x2="65" y2="112"/>
>     <line x1="145" y1="104" x2="145" y2="88"/>
>     <line x1="185" y1="104" x2="185" y2="24"/>
>     <line x1="225" y1="104" x2="225" y2="88"/>
>     <line x1="305" y1="104" x2="305" y2="112"/>
>   </g>
>   <g fill="currentColor" stroke="none">
>     <circle cx="65" cy="112" r="2.8"/>
>     <circle cx="105" cy="104" r="2.3"/>
>     <circle cx="145" cy="88" r="2.8"/>
>     <circle cx="185" cy="24" r="3"/>
>     <circle cx="225" cy="88" r="2.8"/>
>     <circle cx="265" cy="104" r="2.3"/>
>     <circle cx="305" cy="112" r="2.8"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="11" text-anchor="middle">
>     <text x="86" y="21">h(n)</text>
>     <text x="172" y="28">5</text>
>     <text x="145" y="81">1</text>
>     <text x="225" y="81">1</text>
>     <text x="48" y="116">-0,5</text>
>     <text x="322" y="116">-0,5</text>
>     <text x="65" y="128">0</text>
>     <text x="105" y="120">1</text>
>     <text x="145" y="120">2</text>
>     <text x="185" y="120">3</text>
>     <text x="225" y="120">4</text>
>     <text x="265" y="120">5</text>
>     <text x="305" y="128">6</text>
>     <text x="348" y="120">n</text>
>   </g>
> </svg>
>
> Tính các hệ số $a(n)$ (BT 5-3):
>
> - $a(0) = h(3) = 5$
> - $a(1) = 2h(2) = 2$
> - $a(2) = 2h(1) = 0$
> - $a(3) = 2h(0) = -1$
>
> **Kết luận:**
>
> $$A(e^{j\omega}) = 5 + 2\cos\omega - \cos(3\omega)$$

#### Đề bài

**Bài tập 5-8.** Cho $h(n)$ đối xứng, $N = 6$ (gốc $n = 0$ tại phần tử đầu):

$$h(n) = \left\{-\frac{1}{2},\; 1,\; 3,\; 3,\; 1,\; -\frac{1}{2}\right\}$$

Hãy biểu diễn $h(n)$ bằng đồ thị và tìm $A(e^{j\omega})$.

> **Question #1: Đồ thị và hàm biên độ thực $A(e^{j\omega})$ (FIR loại 2, $N = 6$)**
>
> Vẽ đồ thị $h(n)$ và tính hàm biên độ thực $A(e^{j\omega})$.

> **Answer #1: Đồ thị và hàm biên độ thực $A(e^{j\omega})$ (FIR loại 2, $N = 6$)**
>
> Đây là bộ lọc **FIR loại 2** ($N = 6$ chẵn, đối xứng quanh $n = 2{,}5$).
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 340 135" width="340" height="135">
>   <g stroke="currentColor" fill="none" stroke-width="1.4">
>     <line x1="25" y1="98" x2="315" y2="98"/>
>     <polygon points="315,98 307,94 307,102" fill="currentColor" stroke="none"/>
>     <line x1="65" y1="124" x2="65" y2="12"/>
>     <polygon points="65,12 61,20 69,20" fill="currentColor" stroke="none"/>
>     <line x1="65" y1="98" x2="65" y2="108"/>
>     <line x1="105" y1="98" x2="105" y2="78"/>
>     <line x1="145" y1="98" x2="145" y2="38"/>
>     <line x1="185" y1="98" x2="185" y2="38"/>
>     <line x1="225" y1="98" x2="225" y2="78"/>
>     <line x1="265" y1="98" x2="265" y2="108"/>
>   </g>
>   <g fill="currentColor" stroke="none">
>     <circle cx="65" cy="108" r="2.8"/>
>     <circle cx="105" cy="78" r="2.8"/>
>     <circle cx="145" cy="38" r="3"/>
>     <circle cx="185" cy="38" r="3"/>
>     <circle cx="225" cy="78" r="2.8"/>
>     <circle cx="265" cy="108" r="2.8"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="11" text-anchor="middle">
>     <text x="86" y="21">h(n)</text>
>     <text x="145" y="31">3</text>
>     <text x="185" y="31">3</text>
>     <text x="105" y="71">1</text>
>     <text x="225" y="71">1</text>
>     <text x="48" y="112">-0,5</text>
>     <text x="282" y="112">-0,5</text>
>     <text x="65" y="124">0</text>
>     <text x="105" y="114">1</text>
>     <text x="145" y="114">2</text>
>     <text x="185" y="114">3</text>
>     <text x="225" y="114">4</text>
>     <text x="265" y="124">5</text>
>     <text x="308" y="114">n</text>
>   </g>
> </svg>
>
> Tính các hệ số $b(n) = 2h(3 - n)$ (BT 5-4):
>
> - $b(1) = 2h(2) = 6$
> - $b(2) = 2h(1) = 2$
> - $b(3) = 2h(0) = -1$
>
> **Kết luận:**
>
> $$A(e^{j\omega}) = 6\cos\left(\frac{\omega}{2}\right) + 2\cos\left(\frac{3\omega}{2}\right) - \cos\left(\frac{5\omega}{2}\right)$$

#### Đề bài

**Bài tập 5-9.** Cho $h(n)$ phản đối xứng, $N = 7$ (gốc $n = 0$ tại phần tử đầu):

$$h(n) = \left\{-\frac{1}{2},\; -1,\; -2,\; 0,\; 2,\; 1,\; \frac{1}{2}\right\}$$

Hãy biểu diễn $h(n)$ bằng đồ thị và tìm $A(e^{j\omega})$.

> **Question #1: Đồ thị và hàm biên độ thực $A(e^{j\omega})$ (FIR loại 3, $N = 7$)**
>
> Vẽ đồ thị $h(n)$ và tính hàm biên độ thực $A(e^{j\omega})$.

> **Answer #1: Đồ thị và hàm biên độ thực $A(e^{j\omega})$ (FIR loại 3, $N = 7$)**
>
> Đây là bộ lọc **FIR loại 3** ($N = 7$ lẻ, phản đối xứng quanh $n = 3$).
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 380 140" width="380" height="140">
>   <g stroke="currentColor" fill="none" stroke-width="1.4">
>     <line x1="25" y1="70" x2="355" y2="70"/>
>     <polygon points="355,70 347,66 347,74" fill="currentColor" stroke="none"/>
>     <line x1="65" y1="126" x2="65" y2="12"/>
>     <polygon points="65,12 61,20 69,20" fill="currentColor" stroke="none"/>
>     <line x1="65" y1="70" x2="65" y2="80"/>
>     <line x1="105" y1="70" x2="105" y2="90"/>
>     <line x1="145" y1="70" x2="145" y2="110"/>
>     <line x1="225" y1="70" x2="225" y2="30"/>
>     <line x1="265" y1="70" x2="265" y2="50"/>
>     <line x1="305" y1="70" x2="305" y2="60"/>
>   </g>
>   <g fill="currentColor" stroke="none">
>     <circle cx="65" cy="80" r="2.8"/>
>     <circle cx="105" cy="90" r="2.8"/>
>     <circle cx="145" cy="110" r="3"/>
>     <circle cx="185" cy="70" r="2.3"/>
>     <circle cx="225" cy="30" r="3"/>
>     <circle cx="265" cy="50" r="2.8"/>
>     <circle cx="305" cy="60" r="2.8"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="11" text-anchor="middle">
>     <text x="86" y="21">h(n)</text>
>     <text x="48" y="84">-0,5</text>
>     <text x="105" y="104">-1</text>
>     <text x="145" y="124">-2</text>
>     <text x="225" y="23">2</text>
>     <text x="265" y="43">1</text>
>     <text x="305" y="53">0,5</text>
>     <text x="74" y="64">0</text>
>     <text x="105" y="64">1</text>
>     <text x="145" y="64">2</text>
>     <text x="185" y="84">3</text>
>     <text x="225" y="84">4</text>
>     <text x="265" y="84">5</text>
>     <text x="305" y="84">6</text>
>     <text x="348" y="84">n</text>
>   </g>
> </svg>
>
> Tính các hệ số $c(n) = 2h(3 - n)$ (BT 5-5):
>
> - $c(1) = 2h(2) = -4$
> - $c(2) = 2h(1) = -2$
> - $c(3) = 2h(0) = -1$
>
> **Kết luận:**
>
> $$A(e^{j\omega}) = -4\sin\omega - 2\sin(2\omega) - \sin(3\omega)$$

#### Đề bài

**Bài tập 5-10.** Cho $h(n)$ phản đối xứng, $N = 6$ (gốc $n = 0$ tại phần tử đầu):

$$h(n) = \left\{-\frac{1}{2},\; -1,\; -2,\; 2,\; 1,\; \frac{1}{2}\right\}$$

Hãy biểu diễn $h(n)$ bằng đồ thị và tìm $A(e^{j\omega})$.

> **Question #1: Đồ thị và hàm biên độ thực $A(e^{j\omega})$ (FIR loại 4, $N = 6$)**
>
> Vẽ đồ thị $h(n)$ và tính hàm biên độ thực $A(e^{j\omega})$.

> **Answer #1: Đồ thị và hàm biên độ thực $A(e^{j\omega})$ (FIR loại 4, $N = 6$)**
>
> Đây là bộ lọc **FIR loại 4** ($N = 6$ chẵn, phản đối xứng quanh $n = 2{,}5$).
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 340 140" width="340" height="140">
>   <g stroke="currentColor" fill="none" stroke-width="1.4">
>     <line x1="25" y1="70" x2="315" y2="70"/>
>     <polygon points="315,70 307,66 307,74" fill="currentColor" stroke="none"/>
>     <line x1="65" y1="126" x2="65" y2="12"/>
>     <polygon points="65,12 61,20 69,20" fill="currentColor" stroke="none"/>
>     <line x1="65" y1="70" x2="65" y2="80"/>
>     <line x1="105" y1="70" x2="105" y2="90"/>
>     <line x1="145" y1="70" x2="145" y2="110"/>
>     <line x1="185" y1="70" x2="185" y2="30"/>
>     <line x1="225" y1="70" x2="225" y2="50"/>
>     <line x1="265" y1="70" x2="265" y2="60"/>
>   </g>
>   <g fill="currentColor" stroke="none">
>     <circle cx="65" cy="80" r="2.8"/>
>     <circle cx="105" cy="90" r="2.8"/>
>     <circle cx="145" cy="110" r="3"/>
>     <circle cx="185" cy="30" r="3"/>
>     <circle cx="225" cy="50" r="2.8"/>
>     <circle cx="265" cy="60" r="2.8"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="11" text-anchor="middle">
>     <text x="86" y="21">h(n)</text>
>     <text x="48" y="84">-0,5</text>
>     <text x="105" y="104">-1</text>
>     <text x="145" y="124">-2</text>
>     <text x="185" y="23">2</text>
>     <text x="225" y="43">1</text>
>     <text x="265" y="53">0,5</text>
>     <text x="74" y="64">0</text>
>     <text x="105" y="64">1</text>
>     <text x="145" y="64">2</text>
>     <text x="185" y="84">3</text>
>     <text x="225" y="84">4</text>
>     <text x="265" y="84">5</text>
>     <text x="308" y="84">n</text>
>   </g>
> </svg>
>
> Tính các hệ số $d(n) = 2h(3 - n)$ (BT 5-6):
>
> - $d(1) = 2h(2) = -4$
> - $d(2) = 2h(1) = -2$
> - $d(3) = 2h(0) = -1$
>
> **Kết luận:**
>
> $$A(e^{j\omega}) = -4\sin\left(\frac{\omega}{2}\right) - 2\sin\left(\frac{3\omega}{2}\right) - \sin\left(\frac{5\omega}{2}\right)$$

#### Đề bài

**Bài tập 5-11.** Hãy chứng minh biểu thức (5.5.1.1) với $h(n)$ đối xứng ($h(n) = h(N - 1 - n)$):

$$H(Z^{-1}) = Z^{N-1}\,H(Z)$$

> **Question #1: Chứng minh $H(Z^{-1}) = Z^{N-1} H(Z)$ cho bộ lọc FIR đối xứng**
>
> Chứng minh đẳng thức $H(Z^{-1}) = Z^{N-1} H(Z)$ và nêu hệ quả về vị trí điểm không.

> **Answer #1: Chứng minh $H(Z^{-1}) = Z^{N-1} H(Z)$ cho bộ lọc FIR đối xứng**
>
> Xuất phát từ $H(Z) = \sum_{n=0}^{N-1} h(n)\,Z^{-n}$, thay $Z$ bởi $Z^{-1}$:
>
> $$H(Z^{-1}) = \sum_{n=0}^{N-1} h(n)\,Z^{n}$$
>
> Đổi biến $m = N - 1 - n$ (suy ra $n = N - 1 - m$) và áp dụng $h(N - 1 - m) = h(m)$:
>
> $$H(Z^{-1}) = \sum_{m=0}^{N-1} h(N - 1 - m)\,Z^{N - 1 - m} = Z^{N - 1}\sum_{m=0}^{N-1} h(m)\,Z^{-m} = Z^{N - 1}\,H(Z)$$
>
> **Hệ quả:** nếu $Z_0 \ne 0$ là một điểm không của $H(Z)$ ($H(Z_0) = 0$) thì $H(Z_0^{-1}) = Z_0^{N-1} H(Z_0) = 0$, tức **$Z_0^{-1}$ cũng là điểm không của $H(Z)$**.

#### Đề bài

**Bài tập 5-12.** Hãy chứng minh rằng nếu $h(n)$ là thực thì:

$$H^*(Z) = H(Z^*) \qquad (\text{biểu thức 5.5.2.1})$$

và sau đó chứng minh rằng nếu $h(n)$ thực thì $Z_{01}^*$ cũng là điểm không của $H(Z)$ (nếu $Z_{01}$ là điểm không).

> **Question #1: Chứng minh $H^*(Z) = H(Z^*)$ và tính liên hợp của điểm không**
>
> Trình bày chứng minh hai mệnh đề trên khi $h(n)$ là dãy thực.

> **Answer #1: Chứng minh $H^*(Z) = H(Z^*)$ và tính liên hợp của điểm không**
>
> **1. Chứng minh $H^*(Z) = H(Z^*)$:**
>
> $$H^*(Z) = \left[\sum_{n=0}^{N-1} h(n)\,Z^{-n}\right]^* = \sum_{n=0}^{N-1} h^*(n)\,(Z^*)^{-n}$$
>
> Vì $h(n)$ thực nên $h^*(n) = h(n)$, suy ra:
>
> $$H^*(Z) = \sum_{n=0}^{N-1} h(n)\,(Z^*)^{-n} = H(Z^*)$$
>
> **2. Hệ quả về điểm không liên hợp:** nếu $Z_{01}$ là điểm không của $H(Z)$, tức $H(Z_{01}) = 0$, thì:
>
> $$H(Z_{01}^*) = H^*(Z_{01}) = 0^* = 0$$
>
> Do đó $Z_{01}^*$ cũng là điểm không của $H(Z)$ (các điểm không không thực luôn đi thành cặp liên hợp phức).

#### Đề bài

**Bài tập 5-13.** Cho bộ lọc số FIR pha tuyến tính (hệ số thực) có hàm truyền đạt $H(Z)$ với ít nhất hai điểm không là:

$$Z_{01} = \frac{1}{2}\,e^{j\frac{\pi}{4}} \qquad \text{và} \qquad Z_{02} = 1$$

Hãy tìm các điểm không còn lại và đáp ứng xung $h(n)$.

> **Question #1: Tìm các điểm không còn lại và $h(n)$ của bộ lọc FIR pha tuyến tính**
>
> Xác định đầy đủ tập điểm không tối thiểu (kèm minh họa trên mặt phẳng $Z$) và tìm $h(n)$ cho trường hợp bậc tối thiểu (FIR loại 4) cũng như trường hợp đối xứng (FIR loại 1).

> **Answer #1: Tìm các điểm không còn lại và $h(n)$ của bộ lọc FIR pha tuyến tính**
>
> Kết hợp BT 5-11 ($Z_0^{-1}$) và BT 5-12 ($Z_0^*$), điểm không phức $Z_{01} = \frac{1}{2}e^{j\pi/4}$ kéo theo **bộ bốn điểm không**:
>
> $$Z_{01} = \frac{1}{2}e^{j\frac{\pi}{4}}, \quad Z_{01}^* = \frac{1}{2}e^{-j\frac{\pi}{4}}, \quad \frac{1}{Z_{01}} = 2e^{-j\frac{\pi}{4}}, \quad \frac{1}{Z_{01}^*} = 2e^{j\frac{\pi}{4}}$$
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 310 225" width="310" height="225">
>   <g stroke="currentColor" fill="none">
>     <circle cx="135" cy="115" r="56" stroke-width="1.3" stroke-dasharray="4,3"/>
>     <line x1="25" y1="115" x2="285" y2="115" stroke-width="1.3"/>
>     <polygon points="285,115 277,111 277,119" fill="currentColor" stroke="none"/>
>     <line x1="135" y1="215" x2="135" y2="12" stroke-width="1.3"/>
>     <polygon points="135,12 131,20 139,20" fill="currentColor" stroke="none"/>
>     <circle cx="154.8" cy="95.2" r="4" stroke-width="1.8"/>
>     <circle cx="154.8" cy="134.8" r="4" stroke-width="1.8"/>
>     <circle cx="214.2" cy="35.8" r="4" stroke-width="1.8"/>
>     <circle cx="214.2" cy="194.2" r="4" stroke-width="1.8"/>
>     <circle cx="191" cy="115" r="4.2" stroke-width="1.8"/>
>     <line x1="135" y1="115" x2="214.2" y2="35.8" stroke-width="1" stroke-dasharray="3,2"/>
>     <line x1="135" y1="115" x2="214.2" y2="194.2" stroke-width="1" stroke-dasharray="3,2"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="10.5">
>     <text x="266" y="132">Re[Z]</text>
>     <text x="142" y="22">Im[Z]</text>
>     <text x="163" y="92">0,5e^(jπ/4)</text>
>     <text x="163" y="146">0,5e^(-jπ/4)</text>
>     <text x="223" y="40">2e^(jπ/4)</text>
>     <text x="223" y="198">2e^(-jπ/4)</text>
>     <text x="197" y="108">1</text>
>   </g>
> </svg>
>
> Đa thức bậc $4$ ứng với bộ bốn điểm không:
>
> $$P_4(Z^{-1}) = \left(1 - \frac{\sqrt{2}}{2}Z^{-1} + \frac{1}{4}Z^{-2}\right)\left(1 - 2\sqrt{2}Z^{-1} + 4Z^{-2}\right) = 1 - \frac{5\sqrt{2}}{2}Z^{-1} + \frac{25}{4}Z^{-2} - \frac{5\sqrt{2}}{2}Z^{-3} + Z^{-4}$$
>
> Kết hợp với điểm không $Z_{02} = 1$ (nhân tử $1 - Z^{-1}$):
>
> - **Bậc tối thiểu ($N = 6$, FIR loại 4 phản đối xứng):** nhân $P_4(Z^{-1})(1 - Z^{-1})$ (với hệ số khuếch đại $K \in \mathbb{R}\setminus\{0\}$):
>
> $$h(n) = K\left\{1,\; -\left(1 + \frac{5\sqrt{2}}{2}\right),\; \left(\frac{25}{4} + \frac{5\sqrt{2}}{2}\right),\; -\left(\frac{25}{4} + \frac{5\sqrt{2}}{2}\right),\; \left(1 + \frac{5\sqrt{2}}{2}\right),\; -1\right\}$$
>
> Xấp xỉ: $h(n) \approx K\{1,\; -4{,}5355,\; 9{,}7855,\; -9{,}7855,\; 4{,}5355,\; -1\}$.
>
> - **Nếu yêu cầu $h(n)$ đối xứng ($N = 7$, FIR loại 1):** điểm không $Z_{02} = 1$ phải có bội chẵn (thêm $1$ điểm không tại $Z = 1$, nhân $(1 - Z^{-1})^2$):
>
> $$h(n) \approx K\{1,\; -5{,}5355,\; 14{,}3211,\; -19{,}5711,\; 14{,}3211,\; -5{,}5355,\; 1\}$$

#### Đề bài

**Bài tập 5-14.** Hãy định vị các điểm không có thể có của $H(Z)$ (hệ số thực, pha tuyến tính), nếu $h(n)$ có tính chất sau đây:

- a) $h(n)$ đối xứng, $N = 7$
- b) $h(n)$ đối xứng, $N = 8$
- c) $h(n)$ phản đối xứng, $N = 7$
- d) $h(n)$ phản đối xứng, $N = 8$

> **Question #1: Câu a và b (FIR đối xứng: $N = 7$ loại 1 và $N = 8$ loại 2)**
>
> Nêu số điểm không, các điểm không bắt buộc (nếu có) và mọi cấu hình phân bố điểm không có thể có cho câu a ($N = 7$, đối xứng) và câu b ($N = 8$, đối xứng).

> **Answer #1: Câu a và b (FIR đối xứng: $N = 7$ loại 1 và $N = 8$ loại 2)**
>
> Nhớ các đơn vị điểm không pha tuyến tính thực: **bộ $4$** ($r e^{\pm j\theta}, r^{-1}e^{\pm j\theta}$), **cặp thực** ($r, r^{-1}$), **cặp trên vòng đơn vị** ($e^{\pm j\theta}$), và các điểm đơn $Z = \pm 1$.
>
> - **a) FIR loại 1 ($N = 7$, đối xứng, $6$ điểm không):**
>   - **Không bắt buộc** có điểm không tại $Z = 1$ hay $Z = -1$; nếu có thì bội tại mỗi điểm phải là **chẵn**.
>   - Cấu hình có thể (tổng = $6$): $1$ bộ bốn + $1$ cặp (thực hoặc trên $|Z| = 1$ hoặc kép tại $\pm 1$); hoặc $3$ cặp (mỗi cặp là cặp thực, cặp trên $|Z|=1$, hoặc cặp kép tại $\pm 1$).
>
> - **b) FIR loại 2 ($N = 8$, đối xứng, $7$ điểm không):**
>   - **Bắt buộc** có ít nhất một điểm không (bội **lẻ**) tại $Z = -1$ (vì $A(e^{j\pi}) = 0$). Nếu có điểm không tại $Z = 1$ thì bội phải **chẵn**.
>   - $6$ điểm không còn lại phân bố y hệt câu a ($1$ bộ bốn + $1$ cặp, hoặc $3$ cặp).

> **Question #2: Câu c và d (FIR phản đối xứng: $N = 7$ loại 3 và $N = 8$ loại 4)**
>
> Nêu số điểm không, các điểm không bắt buộc và mọi cấu hình phân bố điểm không có thể có cho câu c ($N = 7$, phản đối xứng) và câu d ($N = 8$, phản đối xứng).

> **Answer #2: Câu c và d (FIR phản đối xứng: $N = 7$ loại 3 và $N = 8$ loại 4)**
>
> - **c) FIR loại 3 ($N = 7$, phản đối xứng, $6$ điểm không):**
>   - **Bắt buộc** có ít nhất một điểm không tại $Z = 1$ **và** ít nhất một điểm không tại $Z = -1$ (mỗi điểm có bội **lẻ**, vì $A(e^{j0}) = A(e^{j\pi}) = 0$).
>   - $4$ điểm không còn lại có thể là: $1$ bộ bốn phức; hoặc $2$ cặp (mỗi cặp là cặp nghịch đảo thực, cặp liên hợp trên $|Z| = 1$, hoặc kép tại $\pm 1$).
>
> - **d) FIR loại 4 ($N = 8$, phản đối xứng, $7$ điểm không):**
>   - **Bắt buộc** có ít nhất một điểm không (bội **lẻ**) tại $Z = 1$ (vì $A(e^{j0}) = 0$). Nếu có điểm không tại $Z = -1$ thì bội phải **chẵn**.
>   - $6$ điểm không còn lại có thể là: $1$ bộ bốn + $1$ cặp; hoặc $3$ cặp (thực / liên hợp trên $|Z| = 1$ / kép tại $\pm 1$).


### Dạng 2: Các hàm cửa sổ – tính chất toán học và tỷ số đỉnh

#### Đề bài

**Bài tập 5-15.** Hãy chứng minh rằng trong hệ thức (5.6.2.4):

$$\eta_R = \frac{N}{\dfrac{\left|\sin\left(\frac{3\pi}{N}\cdot\frac{N}{2}\right)\right|}{\left|\sin\left(\frac{3\pi}{N}\cdot\frac{1}{2}\right)\right|}}$$

thì $\displaystyle\lim_{N \to \infty} \eta_R = \dfrac{3\pi}{2}$.

> **Question #1: Chứng minh giới hạn tỷ số đỉnh của cửa sổ chữ nhật $\lim_{N\to\infty}\eta_R = \frac{3\pi}{2}$**
>
> Tính giới hạn $\lim_{N\to\infty}\eta_R$ và nêu ý nghĩa theo dB.

> **Answer #1: Chứng minh giới hạn tỷ số đỉnh của cửa sổ chữ nhật $\lim_{N\to\infty}\eta_R = \frac{3\pi}{2}$**
>
> Rút gọn tử số của mẫu: $\left|\sin\left(\frac{3\pi}{N}\cdot\frac{N}{2}\right)\right| = \left|\sin\left(\frac{3\pi}{2}\right)\right| = |-1| = 1$.
>
> Do đó:
>
> $$\eta_R = N\left|\sin\left(\frac{3\pi}{2N}\right)\right| = \frac{3\pi}{2}\cdot\frac{\sin\left(\frac{3\pi}{2N}\right)}{\frac{3\pi}{2N}}$$
>
> Khi $N \to \infty$, ta có $u = \dfrac{3\pi}{2N} \to 0$ và $\lim_{u\to 0}\dfrac{\sin u}{u} = 1$. Vậy:
>
> $$\lim_{N \to \infty} \eta_R = \frac{3\pi}{2} \approx 4{,}7124 \quad (\text{tức } 20\log_{10}\eta_R \approx 13{,}46\text{ dB})$$
>
> *(Ý nghĩa: độ suy giảm đỉnh thứ cấp so với đỉnh chính của cửa sổ chữ nhật tiến tới hằng số $\approx 13{,}5\text{ dB}$ và không cải thiện dù tăng $N$.)*

#### Đề bài

**Bài tập 5-16.** Hãy tính tích phân xác định sau đây (với $A_R(e^{j\omega}) = \dfrac{\sin(\omega N/2)}{\sin(\omega/2)}$):

$$\int_{-\pi}^{\pi} A_R(e^{j\omega})\,d\omega$$

Cho nhận xét về kết quả thu được.

> **Question #1: Tính $\int_{-\pi}^{\pi} A_R(e^{j\omega})\,d\omega$ và nhận xét**
>
> Tính tích phân cho cả hai trường hợp $N$ lẻ và $N$ chẵn, sau đó nêu nhận xét vật lý về hiện tượng Gibbs.

> **Answer #1: Tính $\int_{-\pi}^{\pi} A_R(e^{j\omega})\,d\omega$ và nhận xét**
>
> - **Với $N$ lẻ:** áp dụng đẳng thức Dirichlet (BT 5-17):
>
> $$A_R(e^{j\omega}) = 1 + 2\sum_{n=1}^{\frac{N-1}{2}} \cos(\omega n)$$
>
> Vì $\int_{-\pi}^{\pi} \cos(\omega n)\,d\omega = 0$ với mọi $n \ge 1$:
>
> $$\int_{-\pi}^{\pi} A_R(e^{j\omega})\,d\omega = \int_{-\pi}^{\pi} 1\,d\omega = 2\pi$$
>
> *(Tổng quát đúng bằng $2\pi\,w_R\left(\frac{N-1}{2}\right) = 2\pi$, không phụ thuộc $N$!)*
>
> - **Với $N$ chẵn:** áp dụng đẳng thức BT 5-18:
>
> $$A_R(e^{j\omega}) = 2\sum_{n=1}^{\frac{N}{2}} \cos\left[\omega\left(n - \frac{1}{2}\right)\right]$$
>
> Tích phân từng số hạng (đặt $k = n - 1$):
>
> $$\int_{-\pi}^{\pi} A_R(e^{j\omega})\,d\omega = 2\sum_{n=1}^{\frac{N}{2}} \frac{2\sin\left[\pi\left(n - \frac{1}{2}\right)\right]}{n - \frac{1}{2}} = 8\sum_{k=0}^{\frac{N}{2}-1} \frac{(-1)^k}{2k + 1}$$
>
> Khi $N \to \infty$, theo chuỗi Leibniz $\sum_{k=0}^{\infty}\frac{(-1)^k}{2k+1} = \frac{\pi}{4}$, tích phân cũng tiến về $8\cdot\frac{\pi}{4} = 2\pi$.
>
> **Nhận xét:** diện tích dưới $A_R(e^{j\omega})$ luôn bằng (hoặc hội tụ về) $2\pi$ khi $N$ thay đổi. Khi tăng $N$, đỉnh chính cao lên ($= N$) và hẹp lại ($\Delta\Omega_R = \frac{4\pi}{N}$) nhưng tỷ số diện tích các thùy phụ không đổi — nên trong phép chập với bộ lọc lý tưởng, dải quá độ hẹp lại song **độ gợn sóng Gibbs không hề giảm**.

#### Đề bài

**Bài tập 5-17.** Chứng minh rằng (với $N$ lẻ — *lưu ý lỗi in trong sách ghi "$n$ lẻ"*):

$$1 + \sum_{n=1}^{\frac{N-1}{2}} 2\cos(\omega n) = \frac{\sin\left(\frac{\omega N}{2}\right)}{\sin\left(\frac{\omega}{2}\right)}$$

> **Question #1: Chứng minh nhân tử Dirichlet cho $N$ lẻ**
>
> Chứng minh đẳng thức $1 + \sum_{n=1}^{\frac{N-1}{2}} 2\cos(\omega n) = \frac{\sin(\omega N/2)}{\sin(\omega/2)}$ ($N$ lẻ).

> **Answer #1: Chứng minh nhân tử Dirichlet cho $N$ lẻ**
>
> Đặt $M = \dfrac{N - 1}{2}$ và ký hiệu vế trái là $S$. Áp dụng công thức Euler $2\cos(\omega n) = e^{j\omega n} + e^{-j\omega n}$:
>
> $$S = 1 + \sum_{n=1}^{M}\left(e^{j\omega n} + e^{-j\omega n}\right) = \sum_{k=-M}^{M} e^{j\omega k}$$
>
> Với $\sin\left(\frac{\omega}{2}\right) \ne 0$, tính tổng cấp số nhân gồm $N = 2M + 1$ số hạng công bội $e^{j\omega}$:
>
> $$S = e^{-j\omega M}\,\frac{1 - e^{j\omega N}}{1 - e^{j\omega}} = e^{-j\omega\frac{N-1}{2}}\,\frac{e^{j\omega\frac{N}{2}}\left(e^{-j\omega\frac{N}{2}} - e^{j\omega\frac{N}{2}}\right)}{e^{j\frac{\omega}{2}}\left(e^{-j\frac{\omega}{2}} - e^{j\frac{\omega}{2}}\right)} = \frac{\sin\left(\frac{\omega N}{2}\right)}{\sin\left(\frac{\omega}{2}\right)}$$
>
> *(Khi $\omega = 2m\pi$: cả hai vế đều bằng $N$.)*

#### Đề bài

**Bài tập 5-18.** Chứng minh rằng (với $N$ chẵn — *lưu ý lỗi in trong sách ghi "$n$ chẵn"*):

$$\sum_{n=1}^{\frac{N}{2}} 2\cos\left[\omega\left(n - \frac{1}{2}\right)\right] = \frac{\sin\left(\frac{\omega N}{2}\right)}{\sin\left(\frac{\omega}{2}\right)}$$

> **Question #1: Chứng minh nhân tử Dirichlet cho $N$ chẵn**
>
> Chứng minh đẳng thức $\sum_{n=1}^{\frac{N}{2}} 2\cos\left[\omega\left(n - \frac{1}{2}\right)\right] = \frac{\sin(\omega N/2)}{\sin(\omega/2)}$ ($N$ chẵn).

> **Answer #1: Chứng minh nhân tử Dirichlet cho $N$ chẵn**
>
> Ký hiệu vế trái là $S$. Nhân hai vế với $\sin\left(\dfrac{\omega}{2}\right)$ và áp dụng công thức tích thành tổng $2\cos A\sin B = \sin(A + B) - \sin(A - B)$:
>
> $$S\sin\left(\frac{\omega}{2}\right) = \sum_{n=1}^{\frac{N}{2}}\left\{\sin(\omega n) - \sin\left[\omega(n - 1)\right]\right\}$$
>
> Đây là tổng sai phân triệt tiêu liên tiếp:
>
> $$S\sin\left(\frac{\omega}{2}\right) = \sin\left(\frac{\omega N}{2}\right) - \sin(0) = \sin\left(\frac{\omega N}{2}\right)$$
>
> Chia hai vế cho $\sin\left(\dfrac{\omega}{2}\right)$ (với $\sin\frac{\omega}{2} \ne 0$):
>
> $$S = \frac{\sin\left(\frac{\omega N}{2}\right)}{\sin\left(\frac{\omega}{2}\right)}$$

#### Đề bài

**Bài tập 5-19.** Chứng minh rằng (với $N$ lẻ):

$$w_T(n)_N = \frac{2}{N - 1}\,w_R(n)_{\frac{N-1}{2}} * w_R(n - 1)_{\frac{N-1}{2}}$$

> **Question #1: Biểu diễn cửa sổ tam giác qua tích chập hai cửa sổ chữ nhật**
>
> Chứng minh $w_T(n)_N = \frac{2}{N-1}\,w_R(n)_{\frac{N-1}{2}} * w_R(n-1)_{\frac{N-1}{2}}$ với $N$ lẻ.

> **Answer #1: Biểu diễn cửa sổ tam giác qua tích chập hai cửa sổ chữ nhật**
>
> Đặt $M = \dfrac{N - 1}{2}$ (nguyên vì $N$ lẻ). Hai cửa sổ chữ nhật là $w_R(n)_M = 1$ trên $[0, M-1]$ và $w_R(n - 1)_M = 1$ trên $[1, M]$.
>
> Tích chập $c(n) = w_R(n)_M * w_R(n - 1)_M$ chỉ khác $0$ trên $[0 + 1,\; (M - 1) + M] = [1,\; 2M - 1] = [1,\; N - 2]$:
>
> - $n = 0$ hoặc $n = N - 1$: $c(n) = 0$.
> - $1 \le n \le M$: số hạng trùng lấn là $n$, nên $c(n) = n$.
> - $M \le n \le 2M - 1 = N - 2$: số hạng trùng lấn là $2M - n = N - 1 - n$, nên $c(n) = N - 1 - n$.
>
> Nhân với $\dfrac{2}{N - 1} = \dfrac{1}{M}$:
>
> $$\frac{2}{N - 1}\,c(n) = \begin{cases} \dfrac{2n}{N - 1} & 0 \le n \le \dfrac{N - 1}{2} \\ 2 - \dfrac{2n}{N - 1} & \dfrac{N - 1}{2} \le n \le N - 1 \\ 0 & n \text{ còn lại} \end{cases} = w_T(n)_N$$

#### Đề bài

**Bài tập 5-20.** Hãy tính tích phân xác định sau đây (với $N$ lẻ):

$$\int_{-\pi}^{\pi} A_T(e^{j\omega})_N\,d\omega$$

Cho nhận xét về kết quả thu được.

> **Question #1: Tính $\int_{-\pi}^{\pi} A_T(e^{j\omega})_N\,d\omega$ bằng định lý Parseval và nhận xét**
>
> Tính $\int_{-\pi}^{\pi} A_T(e^{j\omega})_N\,d\omega$ ($N$ lẻ) và nêu nhận xét so với cửa sổ chữ nhật.

> **Answer #1: Tính $\int_{-\pi}^{\pi} A_T(e^{j\omega})_N\,d\omega$ bằng định lý Parseval và nhận xét**
>
> Đặt $M = \dfrac{N - 1}{2}$. Theo công thức (5.7.3.3), hàm biên độ phổ của cửa sổ tam giác là:
>
> $$A_T(e^{j\omega})_N = \frac{2}{N - 1}\left[\frac{\sin\left(\frac{\omega M}{2}\right)}{\sin\left(\frac{\omega}{2}\right)}\right]^2 = \frac{1}{M}\left|W_R(e^{j\omega})_M\right|^2$$
>
> Áp dụng định lý Parseval cho dãy chữ nhật $w_R(n)_M$:
>
> $$\frac{1}{2\pi}\int_{-\pi}^{\pi} \left|W_R(e^{j\omega})_M\right|^2 d\omega = \sum_{n=0}^{M-1} |w_R(n)_M|^2 = M$$
>
> Suy ra:
>
> $$\int_{-\pi}^{\pi} A_T(e^{j\omega})_N\,d\omega = \frac{1}{M}\cdot(2\pi M) = 2\pi$$
>
> *(Chú ý: kết quả chính xác bằng $2\pi$ với mọi $N$ lẻ, đúng bằng $2\pi\,w_T\left(\frac{N-1}{2}\right)$.)*
>
> **Nhận xét:** cùng có tổng diện tích $2\pi$ như cửa sổ chữ nhật, nhưng $A_T(e^{j\omega})_N \ge 0$ **luôn không âm** (bình phương nhân tử Dirichlet), nên khi chập với bộ lọc lý tưởng sẽ cho đường cong biên độ đơn điệu hơn và **giảm mạnh độ gợn sóng** ở cả dải thông lẫn dải chắn (đánh đổi bằng bề rộng dải quá độ tăng gấp đôi).

#### Đề bài

**Bài tập 5-21.** Hãy chứng minh hệ thức (5.7.3.4) đối với tỷ số đỉnh chính trên đỉnh thứ cấp đầu tiên của cửa sổ tam giác *(lưu ý lỗi in trong sách: tử số in nhầm $\sin^3$ thay vì $\sin$)*:

$$\eta_T = \left(\frac{N - 1}{2}\right)^2 \left(\frac{\sin\frac{3\pi}{N - 1}}{\sin\frac{3\pi}{2}}\right)^2$$

và khi $N \gg 1$ thì $\eta_T \approx \left(\dfrac{3\pi}{2}\right)^2$.

> **Question #1: Chứng minh tỷ số đỉnh của cửa sổ tam giác $\eta_T \approx \left(\frac{3\pi}{2}\right)^2$**
>
> Trình bày các bước suy ra $\eta_T$ và giới hạn khi $N \gg 1$, nêu nhận xét so với $\eta_R$.

> **Answer #1: Chứng minh tỷ số đỉnh của cửa sổ tam giác $\eta_T \approx \left(\frac{3\pi}{2}\right)^2$**
>
> Đặt $M = \dfrac{N - 1}{2}$. Từ (5.7.3.3): $A_T(e^{j\omega})_N = \dfrac{2}{N - 1}\left[\dfrac{\sin(\omega M/2)}{\sin(\omega/2)}\right]^2$.
>
> - **Đỉnh trung tâm ($\omega = 0$):** $\left|A_T(e^{j0})_N\right| = \dfrac{2}{N - 1}\cdot M^2 = \dfrac{N - 1}{2}$.
> - **Đỉnh thứ cấp đầu tiên:** xảy ra gần điểm cực trị $\dfrac{\omega M}{2} = \dfrac{3\pi}{2} \iff \omega = \dfrac{3\pi}{M} = \dfrac{6\pi}{N - 1} \implies \dfrac{\omega}{2} = \dfrac{3\pi}{N - 1}$. Tại đó:
>
> $$\left|A_T\left(e^{j\frac{6\pi}{N-1}}\right)_N\right| = \frac{2}{N - 1}\left(\frac{\sin\frac{3\pi}{2}}{\sin\frac{3\pi}{N - 1}}\right)^2$$
>
> Lập tỷ số $\eta_T = \dfrac{\text{Đỉnh chính}}{\text{Đỉnh phụ đầu}}$:
>
> $$\eta_T = \frac{\frac{N - 1}{2}}{\frac{2}{N - 1}\left(\frac{\sin\frac{3\pi}{2}}{\sin\frac{3\pi}{N - 1}}\right)^2} = \left(\frac{N - 1}{2}\right)^2 \left(\frac{\sin\frac{3\pi}{N - 1}}{\sin\frac{3\pi}{2}}\right)^2$$
>
> Khi $N \gg 1$, ta có $\left|\sin\frac{3\pi}{2}\right| = 1$ và $\sin\left(\frac{3\pi}{N - 1}\right) \approx \frac{3\pi}{N - 1}$:
>
> $$\eta_T \approx \left(\frac{N - 1}{2}\cdot\frac{3\pi}{N - 1}\right)^2 = \left(\frac{3\pi}{2}\right)^2 \approx 22{,}21 \quad (\approx 26{,}9\text{ dB})$$
>
> *(Gấp đôi theo dB so với cửa sổ chữ nhật $\eta_R \approx 13{,}5\text{ dB}$!)*

#### Đề bài

**Bài tập 5-22.** Hãy xác định biểu thức của cửa sổ **Hanning** và **Hamming** với $N = 5$, sau đó vẽ đồ thị của cửa sổ trong miền $n$.

> **Question #1: Biểu thức và đồ thị cửa sổ Hanning và Hamming với $N = 5$**
>
> Tính các giá trị mẫu và vẽ đồ thị của $w_{\text{Han}}(n)_5$ và $w_{\text{Ham}}(n)_5$ trên $0 \le n \le 4$.

> **Answer #1: Biểu thức và đồ thị cửa sổ Hanning và Hamming với $N = 5$**
>
> Thay $N = 5$ ($N - 1 = 4 \implies \frac{2\pi}{N-1} = \frac{\pi}{2}$) vào công thức (5.7.4.2) và (5.7.4.3):
>
> - **Cửa sổ Hanning ($\alpha = 0{,}5$):**
>
> $$w_{\text{Han}}(n)_5 = \begin{cases} 0{,}5 - 0{,}5\cos\left(\dfrac{\pi}{2}n\right) & 0 \le n \le 4 \\ 0 & n \text{ còn lại} \end{cases} \implies \{0,\; 0{,}5,\; 1,\; 0{,}5,\; 0\}$$
>
> - **Cửa sổ Hamming ($\alpha = 0{,}54$):**
>
> $$w_{\text{Ham}}(n)_5 = \begin{cases} 0{,}54 - 0{,}46\cos\left(\dfrac{\pi}{2}n\right) & 0 \le n \le 4 \\ 0 & n \text{ còn lại} \end{cases} \implies \{0{,}08,\; 0{,}54,\; 1,\; 0{,}54,\; 0{,}08\}$$
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 470 135" width="470" height="135">
>   <g stroke="currentColor" fill="none" stroke-width="1.4">
>     <line x1="20" y1="100" x2="215" y2="100"/>
>     <polygon points="215,100 207,96 207,104" fill="currentColor" stroke="none"/>
>     <line x1="55" y1="115" x2="55" y2="16"/>
>     <polygon points="55,16 51,24 59,24" fill="currentColor" stroke="none"/>
>     <line x1="87" y1="100" x2="87" y2="70"/>
>     <line x1="119" y1="100" x2="119" y2="40"/>
>     <line x1="151" y1="100" x2="151" y2="70"/>
>     <line x1="250" y1="100" x2="445" y2="100"/>
>     <polygon points="445,100 437,96 437,104" fill="currentColor" stroke="none"/>
>     <line x1="285" y1="115" x2="285" y2="16"/>
>     <polygon points="285,16 281,24 289,24" fill="currentColor" stroke="none"/>
>     <line x1="285" y1="100" x2="285" y2="95.2"/>
>     <line x1="317" y1="100" x2="317" y2="67.6"/>
>     <line x1="349" y1="100" x2="349" y2="40"/>
>     <line x1="381" y1="100" x2="381" y2="67.6"/>
>     <line x1="413" y1="100" x2="413" y2="95.2"/>
>   </g>
>   <g fill="currentColor" stroke="none">
>     <circle cx="55" cy="100" r="2.5"/><circle cx="87" cy="70" r="2.8"/>
>     <circle cx="119" cy="40" r="3"/><circle cx="151" cy="70" r="2.8"/>
>     <circle cx="183" cy="100" r="2.5"/>
>     <circle cx="285" cy="95.2" r="2.5"/><circle cx="317" cy="67.6" r="2.8"/>
>     <circle cx="349" cy="40" r="3"/><circle cx="381" cy="67.6" r="2.8"/>
>     <circle cx="413" cy="95.2" r="2.5"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="10.5" text-anchor="middle">
>     <text x="108" y="24">w_Han(n)₅</text>
>     <text x="119" y="33">1</text>
>     <text x="87" y="63">0,5</text>
>     <text x="151" y="63">0,5</text>
>     <text x="55" y="116">0</text><text x="87" y="116">1</text><text x="119" y="116">2</text>
>     <text x="151" y="116">3</text><text x="183" y="116">4</text><text x="208" y="116">n</text>
>     <text x="342" y="24">w_Ham(n)₅</text>
>     <text x="349" y="33">1</text>
>     <text x="317" y="60">0,54</text>
>     <text x="381" y="60">0,54</text>
>     <text x="272" y="94">0,08</text>
>     <text x="426" y="94">0,08</text>
>     <text x="285" y="116">0</text><text x="317" y="116">1</text><text x="349" y="116">2</text>
>     <text x="381" y="116">3</text><text x="413" y="116">4</text><text x="438" y="116">n</text>
>   </g>
> </svg>


### Dạng 3: Tổng hợp bộ lọc số FIR bằng phương pháp cửa sổ và vẽ sơ đồ bộ lọc

#### Đề bài

**Bài tập 5-23.** Hãy tổng hợp bộ lọc số **thông thấp** FIR pha tuyến tính với $N = 9$, $\omega_c = \dfrac{\pi}{4}$ bằng phương pháp **cửa sổ chữ nhật**. Sau đó vẽ sơ đồ bộ lọc.

> **Question #1: Tính đáp ứng xung $h_d(n)$ và hàm truyền đạt $H_d(Z)$ (BT 5-23)**
>
> Tính đầy đủ các hệ số $h_d(n)$ ($0 \le n \le 8$) và viết $H_d(Z)$ cho bộ lọc thông thấp $N = 9$, $\omega_c = \frac{\pi}{4}$ dùng cửa sổ chữ nhật.

> **Answer #1: Tính đáp ứng xung $h_d(n)$ và hàm truyền đạt $H_d(Z)$ (BT 5-23)**
>
> Tâm đối xứng $\alpha = \dfrac{N - 1}{2} = 4$. Đáp ứng xung lý tưởng:
>
> $$h(n) = \frac{\sin\left[\frac{\pi}{4}(n - 4)\right]}{\pi(n - 4)} \qquad \left(h(4) = \frac{\omega_c}{\pi} = \frac{1}{4}\right)$$
>
> Cửa sổ chữ nhật: $w_R(n)_9 = 1$ với $0 \le n \le 8$, nên $h_d(n) = h(n)$ trên $[0, 8]$ và đối xứng $h_d(n) = h_d(8 - n)$:
>
> | $n$ | $4$ | $3, 5$ | $2, 6$ | $1, 7$ | $0, 8$ |
> |---|---|---|---|---|---|
> | $h_d(n)$ | $\frac{1}{4} = 0{,}2500$ | $\frac{\sqrt{2}}{2\pi} \approx 0{,}2251$ | $\frac{1}{2\pi} \approx 0{,}1592$ | $\frac{\sqrt{2}}{6\pi} \approx 0{,}0750$ | $0$ |
>
> *(Chú ý $h_d(0) = h_d(8) = \frac{\sin(\pi)}{4\pi} = 0$ nên bậc thực tế giảm xuống $7$.)*
>
> Hàm truyền đạt:
>
> $$H_d(Z) = 0{,}0750(Z^{-1} + Z^{-7}) + 0{,}1592(Z^{-2} + Z^{-6}) + 0{,}2251(Z^{-3} + Z^{-5}) + 0{,}25\,Z^{-4}$$

> **Question #2: Vẽ sơ đồ thực hiện bộ lọc FIR (BT 5-23)**
>
> Vẽ sơ đồ cấu trúc trực tiếp của bộ lọc thông thấp FIR vừa tổng hợp ở BT 5-23.

> **Answer #2: Vẽ sơ đồ thực hiện bộ lọc FIR (BT 5-23)**
>
> Vì $h_d(0) = h_d(8) = 0$ nên chỉ cần $7$ khối trễ $Z^{-1}$ (lấy ra sau các khối trễ $1 \dots 7$):
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 360 315" width="360" height="315">
>   <g stroke="currentColor" fill="none" stroke-width="1.4">
>     <line x1="25" y1="24" x2="90" y2="24"/>
>     <line x1="90" y1="24" x2="90" y2="294"/>
>     <rect x="72" y="34" width="36" height="20"/>
>     <rect x="72" y="72" width="36" height="20"/>
>     <rect x="72" y="110" width="36" height="20"/>
>     <rect x="72" y="148" width="36" height="20"/>
>     <rect x="72" y="186" width="36" height="20"/>
>     <rect x="72" y="224" width="36" height="20"/>
>     <rect x="72" y="262" width="36" height="20"/>
>     <line x1="90" y1="64" x2="176" y2="64"/>
>     <polygon points="176,56 176,72 192,64"/>
>     <line x1="192" y1="64" x2="258" y2="64"/>
>     <circle cx="270" cy="64" r="11"/>
>     <line x1="281" y1="64" x2="340" y2="64"/>
>     <polygon points="340,64 332,60 332,68" fill="currentColor" stroke="none"/>
>     <line x1="90" y1="102" x2="176" y2="102"/>
>     <polygon points="176,94 176,110 192,102"/>
>     <line x1="192" y1="102" x2="258" y2="102"/>
>     <circle cx="270" cy="102" r="11"/>
>     <line x1="270" y1="91" x2="270" y2="75"/>
>     <line x1="90" y1="140" x2="176" y2="140"/>
>     <polygon points="176,132 176,148 192,140"/>
>     <line x1="192" y1="140" x2="258" y2="140"/>
>     <circle cx="270" cy="140" r="11"/>
>     <line x1="270" y1="129" x2="270" y2="113"/>
>     <line x1="90" y1="178" x2="176" y2="178"/>
>     <polygon points="176,170 176,186 192,178"/>
>     <line x1="192" y1="178" x2="258" y2="178"/>
>     <circle cx="270" cy="178" r="11"/>
>     <line x1="270" y1="167" x2="270" y2="151"/>
>     <line x1="90" y1="216" x2="176" y2="216"/>
>     <polygon points="176,208 176,224 192,216"/>
>     <line x1="192" y1="216" x2="258" y2="216"/>
>     <circle cx="270" cy="216" r="11"/>
>     <line x1="270" y1="205" x2="270" y2="189"/>
>     <line x1="90" y1="254" x2="176" y2="254"/>
>     <polygon points="176,246 176,262 192,254"/>
>     <line x1="192" y1="254" x2="258" y2="254"/>
>     <circle cx="270" cy="254" r="11"/>
>     <line x1="270" y1="243" x2="270" y2="227"/>
>     <line x1="90" y1="294" x2="176" y2="294"/>
>     <polygon points="176,286 176,302 192,294"/>
>     <line x1="192" y1="294" x2="270" y2="294"/>
>     <line x1="270" y1="294" x2="270" y2="265"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="10.5" text-anchor="middle">
>     <text x="50" y="18">x(n)</text>
>     <text x="315" y="56">y(n)</text>
>     <text x="90" y="48">Z⁻¹</text><text x="90" y="86">Z⁻¹</text>
>     <text x="90" y="124">Z⁻¹</text><text x="90" y="162">Z⁻¹</text>
>     <text x="90" y="200">Z⁻¹</text><text x="90" y="238">Z⁻¹</text>
>     <text x="90" y="276">Z⁻¹</text>
>     <text x="184" y="53">0,0750</text>
>     <text x="184" y="91">0,1592</text>
>     <text x="184" y="129">0,2251</text>
>     <text x="184" y="167">0,2500</text>
>     <text x="184" y="205">0,2251</text>
>     <text x="184" y="243">0,1592</text>
>     <text x="184" y="283">0,0750</text>
>     <text x="270" y="69" font-size="14">+</text>
>     <text x="270" y="107" font-size="14">+</text>
>     <text x="270" y="145" font-size="14">+</text>
>     <text x="270" y="183" font-size="14">+</text>
>     <text x="270" y="221" font-size="14">+</text>
>     <text x="270" y="259" font-size="14">+</text>
>   </g>
> </svg>

#### Đề bài

**Bài tập 5-24.** Hãy tổng hợp bộ lọc số **thông cao** FIR pha tuyến tính với $N = 9$, $\omega_c = \dfrac{\pi}{2}$ bằng phương pháp **cửa sổ tam giác**. Sau đó vẽ sơ đồ bộ lọc.

> **Question #1: Tính đáp ứng xung $h_d(n)$ và hàm truyền đạt $H_d(Z)$ (BT 5-24)**
>
> Tính các giá trị $h(n)$, $w_T(n)_9$, $h_d(n)$ ($0 \le n \le 8$) và viết $H_d(Z)$.

> **Answer #1: Tính đáp ứng xung $h_d(n)$ và hàm truyền đạt $H_d(Z)$ (BT 5-24)**
>
> Tâm đối xứng $\alpha = 4$. Đáp ứng xung bộ lọc thông cao lý tưởng ($\omega_c = \frac{\pi}{2}$):
>
> $$h(n) = \delta(n - 4) - \frac{\sin\left[\frac{\pi}{2}(n - 4)\right]}{\pi(n - 4)}$$
>
> Cửa sổ tam giác $N = 9$: $w_T(n)_9 = \frac{n}{4}$ ($0 \le n \le 4$) và $w_T(8 - n) = w_T(n)$. Nhân $h_d(n) = h(n)\,w_T(n)_9$:
>
> | $n$ | $4$ | $3, 5$ | $2, 6$ | $1, 7$ | $0, 8$ |
> |---|---|---|---|---|---|
> | $h(n)$ | $0{,}5$ | $-\frac{1}{\pi} \approx -0{,}3183$ | $0$ | $\frac{1}{3\pi} \approx 0{,}1061$ | $0$ |
> | $w_T(n)_9$ | $1$ | $0{,}75$ | $0{,}5$ | $0{,}25$ | $0$ |
> | $h_d(n)$ | $0{,}5$ | $-\frac{3}{4\pi} \approx -0{,}2387$ | $0$ | $\frac{1}{12\pi} \approx 0{,}0265$ | $0$ |
>
> Hàm truyền đạt:
>
> $$H_d(Z) = 0{,}0265(Z^{-1} + Z^{-7}) - 0{,}2387(Z^{-3} + Z^{-5}) + 0{,}5\,Z^{-4}$$

> **Question #2: Vẽ sơ đồ thực hiện bộ lọc FIR (BT 5-24)**
>
> Vẽ sơ đồ cấu trúc trực tiếp của bộ lọc thông cao FIR vừa tổng hợp ở BT 5-24.

> **Answer #2: Vẽ sơ đồ thực hiện bộ lọc FIR (BT 5-24)**
>
> Chỉ có $5$ hệ số khác $0$ tại $n = 1, 3, 4, 5, 7$ (dùng $7$ khối trễ $Z^{-1}$):
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 360 315" width="360" height="315">
>   <g stroke="currentColor" fill="none" stroke-width="1.4">
>     <line x1="25" y1="24" x2="90" y2="24"/>
>     <line x1="90" y1="24" x2="90" y2="294"/>
>     <rect x="72" y="34" width="36" height="20"/>
>     <rect x="72" y="72" width="36" height="20"/>
>     <rect x="72" y="110" width="36" height="20"/>
>     <rect x="72" y="148" width="36" height="20"/>
>     <rect x="72" y="186" width="36" height="20"/>
>     <rect x="72" y="224" width="36" height="20"/>
>     <rect x="72" y="262" width="36" height="20"/>
>     <line x1="90" y1="64" x2="176" y2="64"/>
>     <polygon points="176,56 176,72 192,64"/>
>     <line x1="192" y1="64" x2="258" y2="64"/>
>     <circle cx="270" cy="64" r="11"/>
>     <line x1="281" y1="64" x2="340" y2="64"/>
>     <polygon points="340,64 332,60 332,68" fill="currentColor" stroke="none"/>
>     <line x1="90" y1="140" x2="176" y2="140"/>
>     <polygon points="176,132 176,148 192,140"/>
>     <line x1="192" y1="140" x2="258" y2="140"/>
>     <circle cx="270" cy="140" r="11"/>
>     <line x1="270" y1="129" x2="270" y2="75"/>
>     <line x1="90" y1="178" x2="176" y2="178"/>
>     <polygon points="176,170 176,186 192,178"/>
>     <line x1="192" y1="178" x2="258" y2="178"/>
>     <circle cx="270" cy="178" r="11"/>
>     <line x1="270" y1="167" x2="270" y2="151"/>
>     <line x1="90" y1="216" x2="176" y2="216"/>
>     <polygon points="176,208 176,224 192,216"/>
>     <line x1="192" y1="216" x2="258" y2="216"/>
>     <circle cx="270" cy="216" r="11"/>
>     <line x1="270" y1="205" x2="270" y2="189"/>
>     <line x1="90" y1="294" x2="176" y2="294"/>
>     <polygon points="176,286 176,302 192,294"/>
>     <line x1="192" y1="294" x2="270" y2="294"/>
>     <line x1="270" y1="294" x2="270" y2="227"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="10.5" text-anchor="middle">
>     <text x="50" y="18">x(n)</text>
>     <text x="315" y="56">y(n)</text>
>     <text x="90" y="48">Z⁻¹</text><text x="90" y="86">Z⁻¹</text>
>     <text x="90" y="124">Z⁻¹</text><text x="90" y="162">Z⁻¹</text>
>     <text x="90" y="200">Z⁻¹</text><text x="90" y="238">Z⁻¹</text>
>     <text x="90" y="276">Z⁻¹</text>
>     <text x="184" y="53">0,0265</text>
>     <text x="184" y="129">-0,2387</text>
>     <text x="184" y="167">0,5000</text>
>     <text x="184" y="205">-0,2387</text>
>     <text x="184" y="283">0,0265</text>
>     <text x="270" y="69" font-size="14">+</text>
>     <text x="270" y="145" font-size="14">+</text>
>     <text x="270" y="183" font-size="14">+</text>
>     <text x="270" y="221" font-size="14">+</text>
>   </g>
> </svg>

#### Đề bài

**Bài tập 5-25.** Hãy tổng hợp bộ lọc số **thông dải** FIR pha tuyến tính với $N = 7$, $\omega_{c1} = \dfrac{\pi}{3}$, $\omega_{c2} = \dfrac{\pi}{2}$ bằng phương pháp **cửa sổ Hanning**. Sau đó vẽ sơ đồ bộ lọc.

> **Question #1: Tính đáp ứng xung $h_d(n)$ và hàm truyền đạt $H_d(Z)$ (BT 5-25)**
>
> Tính các giá trị $h(n)$, $w_{\text{Han}}(n)_7$, $h_d(n)$ ($0 \le n \le 6$) và viết $H_d(Z)$.

> **Answer #1: Tính đáp ứng xung $h_d(n)$ và hàm truyền đạt $H_d(Z)$ (BT 5-25)**
>
> Tâm đối xứng $\alpha = 3$. Đáp ứng xung bộ lọc thông dải lý tưởng:
>
> $$h(n) = \frac{\sin\left[\frac{\pi}{2}(n - 3)\right] - \sin\left[\frac{\pi}{3}(n - 3)\right]}{\pi(n - 3)} \qquad \left(h(3) = \frac{\omega_{c2} - \omega_{c1}}{\pi} = \frac{1}{6}\right)$$
>
> Cửa sổ Hanning $N = 7$: $w_{\text{Han}}(n)_7 = 0{,}5 - 0{,}5\cos\left(\frac{\pi n}{3}\right)$. Lập bảng đối xứng $h_d(n) = h_d(6 - n)$:
>
> | $n$ | $3$ | $2, 4$ | $1, 5$ | $0, 6$ |
> |---|---|---|---|---|
> | $h(n)$ | $0{,}1667$ | $0{,}0426$ | $-0{,}1378$ | $-0{,}1061$ |
> | $w_{\text{Han}}(n)_7$ | $1$ | $0{,}75$ | $0{,}25$ | $0$ |
> | $h_d(n)$ | $0{,}1667$ | $0{,}0320$ | $-0{,}0345$ | $0$ |
>
> Hàm truyền đạt:
>
> $$H_d(Z) = -0{,}0345(Z^{-1} + Z^{-5}) + 0{,}0320(Z^{-2} + Z^{-4}) + 0{,}1667\,Z^{-3}$$

> **Question #2: Vẽ sơ đồ thực hiện bộ lọc FIR (BT 5-25)**
>
> Vẽ sơ đồ cấu trúc trực tiếp của bộ lọc thông dải FIR vừa tổng hợp ở BT 5-25.

> **Answer #2: Vẽ sơ đồ thực hiện bộ lọc FIR (BT 5-25)**
>
> Do $h_d(0) = h_d(6) = 0$ nên cần $5$ khối trễ $Z^{-1}$ (lấy ra tại $n = 1, 2, 3, 4, 5$):
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 360 238" width="360" height="238">
>   <g stroke="currentColor" fill="none" stroke-width="1.4">
>     <line x1="25" y1="24" x2="90" y2="24"/>
>     <line x1="90" y1="24" x2="90" y2="216"/>
>     <rect x="72" y="34" width="36" height="20"/>
>     <rect x="72" y="72" width="36" height="20"/>
>     <rect x="72" y="110" width="36" height="20"/>
>     <rect x="72" y="148" width="36" height="20"/>
>     <rect x="72" y="186" width="36" height="20"/>
>     <line x1="90" y1="64" x2="176" y2="64"/>
>     <polygon points="176,56 176,72 192,64"/>
>     <line x1="192" y1="64" x2="258" y2="64"/>
>     <circle cx="270" cy="64" r="11"/>
>     <line x1="281" y1="64" x2="340" y2="64"/>
>     <polygon points="340,64 332,60 332,68" fill="currentColor" stroke="none"/>
>     <line x1="90" y1="102" x2="176" y2="102"/>
>     <polygon points="176,94 176,110 192,102"/>
>     <line x1="192" y1="102" x2="258" y2="102"/>
>     <circle cx="270" cy="102" r="11"/>
>     <line x1="270" y1="91" x2="270" y2="75"/>
>     <line x1="90" y1="140" x2="176" y2="140"/>
>     <polygon points="176,132 176,148 192,140"/>
>     <line x1="192" y1="140" x2="258" y2="140"/>
>     <circle cx="270" cy="140" r="11"/>
>     <line x1="270" y1="129" x2="270" y2="113"/>
>     <line x1="90" y1="178" x2="176" y2="178"/>
>     <polygon points="176,170 176,186 192,178"/>
>     <line x1="192" y1="178" x2="258" y2="178"/>
>     <circle cx="270" cy="178" r="11"/>
>     <line x1="270" y1="167" x2="270" y2="151"/>
>     <line x1="90" y1="216" x2="176" y2="216"/>
>     <polygon points="176,208 176,224 192,216"/>
>     <line x1="192" y1="216" x2="270" y2="216"/>
>     <line x1="270" y1="216" x2="270" y2="189"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="10.5" text-anchor="middle">
>     <text x="50" y="18">x(n)</text>
>     <text x="315" y="56">y(n)</text>
>     <text x="90" y="48">Z⁻¹</text><text x="90" y="86">Z⁻¹</text>
>     <text x="90" y="124">Z⁻¹</text><text x="90" y="162">Z⁻¹</text>
>     <text x="90" y="200">Z⁻¹</text>
>     <text x="184" y="53">-0,0345</text>
>     <text x="184" y="91">0,0320</text>
>     <text x="184" y="129">0,1667</text>
>     <text x="184" y="167">0,0320</text>
>     <text x="184" y="205">-0,0345</text>
>     <text x="270" y="69" font-size="14">+</text>
>     <text x="270" y="107" font-size="14">+</text>
>     <text x="270" y="145" font-size="14">+</text>
>     <text x="270" y="183" font-size="14">+</text>
>   </g>
> </svg>

#### Đề bài

**Bài tập 5-26.** Hãy tổng hợp bộ lọc số **chắn dải** FIR pha tuyến tính với $N = 7$, $\omega_{c1} = \dfrac{\pi}{3}$, $\omega_{c2} = \dfrac{\pi}{2}$ bằng phương pháp **cửa sổ Hamming**. Sau đó vẽ sơ đồ bộ lọc.

> **Question #1: Tính đáp ứng xung $h_d(n)$ và hàm truyền đạt $H_d(Z)$ (BT 5-26)**
>
> Tính các giá trị $h(n)$, $w_{\text{Ham}}(n)_7$, $h_d(n)$ ($0 \le n \le 6$) và viết $H_d(Z)$.

> **Answer #1: Tính đáp ứng xung $h_d(n)$ và hàm truyền đạt $H_d(Z)$ (BT 5-26)**
>
> Tâm đối xứng $\alpha = 3$. Đáp ứng xung bộ lọc chắn dải lý tưởng $h(n) = \delta(n - 3) - h_{BPF}(n)$ (dùng lại $h_{BPF}$ từ BT 5-25):
>
> $$h(n) = \delta(n - 3) - \frac{\sin\left[\frac{\pi}{2}(n - 3)\right] - \sin\left[\frac{\pi}{3}(n - 3)\right]}{\pi(n - 3)}$$
>
> Cửa sổ Hamming $N = 7$: $w_{\text{Ham}}(n)_7 = 0{,}54 - 0{,}46\cos\left(\frac{\pi n}{3}\right)$. Lập bảng đối xứng $h_d(n) = h_d(6 - n)$:
>
> | $n$ | $3$ | $2, 4$ | $1, 5$ | $0, 6$ |
> |---|---|---|---|---|
> | $h(n)$ | $0{,}8333$ | $-0{,}0426$ | $0{,}1378$ | $0{,}1061$ |
> | $w_{\text{Ham}}(n)_7$ | $1$ | $0{,}77$ | $0{,}31$ | $0{,}08$ |
> | $h_d(n)$ | $0{,}8333$ | $-0{,}0328$ | $0{,}0427$ | $0{,}0085$ |
>
> Hàm truyền đạt:
>
> $$H_d(Z) = 0{,}0085(1 + Z^{-6}) + 0{,}0427(Z^{-1} + Z^{-5}) - 0{,}0328(Z^{-2} + Z^{-4}) + 0{,}8333\,Z^{-3}$$

> **Question #2: Vẽ sơ đồ thực hiện bộ lọc FIR (BT 5-26)**
>
> Vẽ sơ đồ cấu trúc trực tiếp của bộ lọc chắn dải FIR vừa tổng hợp ở BT 5-26.

> **Answer #2: Vẽ sơ đồ thực hiện bộ lọc FIR (BT 5-26)**
>
> Cả $7$ hệ số đều khác $0$ nên cần $6$ khối trễ $Z^{-1}$ và lấy tín hiệu từ $n = 0 \dots 6$:
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 360 278" width="360" height="278">
>   <g stroke="currentColor" fill="none" stroke-width="1.4">
>     <line x1="25" y1="26" x2="176" y2="26"/>
>     <polygon points="176,18 176,34 192,26"/>
>     <line x1="192" y1="26" x2="258" y2="26"/>
>     <circle cx="270" cy="26" r="11"/>
>     <line x1="281" y1="26" x2="340" y2="26"/>
>     <polygon points="340,26 332,22 332,30" fill="currentColor" stroke="none"/>
>     <line x1="90" y1="26" x2="90" y2="256"/>
>     <rect x="72" y="36" width="36" height="20"/>
>     <rect x="72" y="74" width="36" height="20"/>
>     <rect x="72" y="112" width="36" height="20"/>
>     <rect x="72" y="150" width="36" height="20"/>
>     <rect x="72" y="188" width="36" height="20"/>
>     <rect x="72" y="226" width="36" height="20"/>
>     <line x1="90" y1="64" x2="176" y2="64"/>
>     <polygon points="176,56 176,72 192,64"/>
>     <line x1="192" y1="64" x2="258" y2="64"/>
>     <circle cx="270" cy="64" r="11"/>
>     <line x1="270" y1="53" x2="270" y2="37"/>
>     <line x1="90" y1="102" x2="176" y2="102"/>
>     <polygon points="176,94 176,110 192,102"/>
>     <line x1="192" y1="102" x2="258" y2="102"/>
>     <circle cx="270" cy="102" r="11"/>
>     <line x1="270" y1="91" x2="270" y2="75"/>
>     <line x1="90" y1="140" x2="176" y2="140"/>
>     <polygon points="176,132 176,148 192,140"/>
>     <line x1="192" y1="140" x2="258" y2="140"/>
>     <circle cx="270" cy="140" r="11"/>
>     <line x1="270" y1="129" x2="270" y2="113"/>
>     <line x1="90" y1="178" x2="176" y2="178"/>
>     <polygon points="176,170 176,186 192,178"/>
>     <line x1="192" y1="178" x2="258" y2="178"/>
>     <circle cx="270" cy="178" r="11"/>
>     <line x1="270" y1="167" x2="270" y2="151"/>
>     <line x1="90" y1="216" x2="176" y2="216"/>
>     <polygon points="176,208 176,224 192,216"/>
>     <line x1="192" y1="216" x2="258" y2="216"/>
>     <circle cx="270" cy="216" r="11"/>
>     <line x1="270" y1="205" x2="270" y2="189"/>
>     <line x1="90" y1="256" x2="176" y2="256"/>
>     <polygon points="176,248 176,264 192,256"/>
>     <line x1="192" y1="256" x2="270" y2="256"/>
>     <line x1="270" y1="256" x2="270" y2="227"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="10.5" text-anchor="middle">
>     <text x="50" y="42">x(n)</text>
>     <text x="315" y="42">y(n)</text>
>     <text x="90" y="50">Z⁻¹</text><text x="90" y="88">Z⁻¹</text>
>     <text x="90" y="126">Z⁻¹</text><text x="90" y="164">Z⁻¹</text>
>     <text x="90" y="202">Z⁻¹</text><text x="90" y="240">Z⁻¹</text>
>     <text x="184" y="15">0,0085</text>
>     <text x="184" y="53">0,0427</text>
>     <text x="184" y="91">-0,0328</text>
>     <text x="184" y="129">0,8333</text>
>     <text x="184" y="167">-0,0328</text>
>     <text x="184" y="205">0,0427</text>
>     <text x="184" y="245">0,0085</text>
>     <text x="270" y="31" font-size="14">+</text>
>     <text x="270" y="69" font-size="14">+</text>
>     <text x="270" y="107" font-size="14">+</text>
>     <text x="270" y="145" font-size="14">+</text>
>     <text x="270" y="183" font-size="14">+</text>
>     <text x="270" y="221" font-size="14">+</text>
>   </g>
> </svg>

#### Đề bài

**Bài tập 5-27.** Hãy tổng hợp bộ lọc số **thông cao** FIR pha tuyến tính với $N = 7$, $\omega_c = \dfrac{\pi}{3}$ bằng phương pháp **cửa sổ Blackman**. Sau đó vẽ sơ đồ bộ lọc.

> **Question #1: Tính đáp ứng xung $h_d(n)$ và hàm truyền đạt $H_d(Z)$ (BT 5-27)**
>
> Tính các giá trị $h(n)$, $w_B(n)_7$, $h_d(n)$ ($0 \le n \le 6$) và viết $H_d(Z)$.

> **Answer #1: Tính đáp ứng xung $h_d(n)$ và hàm truyền đạt $H_d(Z)$ (BT 5-27)**
>
> Tâm đối xứng $\alpha = 3$. Đáp ứng xung bộ lọc thông cao lý tưởng ($\omega_c = \frac{\pi}{3}$):
>
> $$h(n) = \delta(n - 3) - \frac{\sin\left[\frac{\pi}{3}(n - 3)\right]}{\pi(n - 3)} \qquad \left(h(3) = 1 - \frac{1}{3} = \frac{2}{3}\right)$$
>
> Cửa sổ Blackman $N = 7$: $w_B(n)_7 = 0{,}42 - 0{,}5\cos\left(\frac{\pi n}{3}\right) + 0{,}08\cos\left(\frac{2\pi n}{3}\right)$. Lập bảng đối xứng $h_d(n) = h_d(6 - n)$:
>
> | $n$ | $3$ | $2, 4$ | $1, 5$ | $0, 6$ |
> |---|---|---|---|---|
> | $h(n)$ | $0{,}6667$ | $-0{,}2757$ | $-0{,}1378$ | $0$ |
> | $w_B(n)_7$ | $1$ | $0{,}63$ | $0{,}13$ | $0$ |
> | $h_d(n)$ | $0{,}6667$ | $-0{,}1737$ | $-0{,}0179$ | $0$ |
>
> Hàm truyền đạt:
>
> $$H_d(Z) = -0{,}0179(Z^{-1} + Z^{-5}) - 0{,}1737(Z^{-2} + Z^{-4}) + 0{,}6667\,Z^{-3}$$

> **Question #2: Vẽ sơ đồ thực hiện bộ lọc FIR (BT 5-27)**
>
> Vẽ sơ đồ cấu trúc trực tiếp của bộ lọc thông cao FIR vừa tổng hợp ở BT 5-27.

> **Answer #2: Vẽ sơ đồ thực hiện bộ lọc FIR (BT 5-27)**
>
> Do $h_d(0) = h_d(6) = 0$ nên cần $5$ khối trễ $Z^{-1}$ (lấy ra tại $n = 1, 2, 3, 4, 5$):
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 360 238" width="360" height="238">
>   <g stroke="currentColor" fill="none" stroke-width="1.4">
>     <line x1="25" y1="24" x2="90" y2="24"/>
>     <line x1="90" y1="24" x2="90" y2="216"/>
>     <rect x="72" y="34" width="36" height="20"/>
>     <rect x="72" y="72" width="36" height="20"/>
>     <rect x="72" y="110" width="36" height="20"/>
>     <rect x="72" y="148" width="36" height="20"/>
>     <rect x="72" y="186" width="36" height="20"/>
>     <line x1="90" y1="64" x2="176" y2="64"/>
>     <polygon points="176,56 176,72 192,64"/>
>     <line x1="192" y1="64" x2="258" y2="64"/>
>     <circle cx="270" cy="64" r="11"/>
>     <line x1="281" y1="64" x2="340" y2="64"/>
>     <polygon points="340,64 332,60 332,68" fill="currentColor" stroke="none"/>
>     <line x1="90" y1="102" x2="176" y2="102"/>
>     <polygon points="176,94 176,110 192,102"/>
>     <line x1="192" y1="102" x2="258" y2="102"/>
>     <circle cx="270" cy="102" r="11"/>
>     <line x1="270" y1="91" x2="270" y2="75"/>
>     <line x1="90" y1="140" x2="176" y2="140"/>
>     <polygon points="176,132 176,148 192,140"/>
>     <line x1="192" y1="140" x2="258" y2="140"/>
>     <circle cx="270" cy="140" r="11"/>
>     <line x1="270" y1="129" x2="270" y2="113"/>
>     <line x1="90" y1="178" x2="176" y2="178"/>
>     <polygon points="176,170 176,186 192,178"/>
>     <line x1="192" y1="178" x2="258" y2="178"/>
>     <circle cx="270" cy="178" r="11"/>
>     <line x1="270" y1="167" x2="270" y2="151"/>
>     <line x1="90" y1="216" x2="176" y2="216"/>
>     <polygon points="176,208 176,224 192,216"/>
>     <line x1="192" y1="216" x2="270" y2="216"/>
>     <line x1="270" y1="216" x2="270" y2="189"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="10.5" text-anchor="middle">
>     <text x="50" y="18">x(n)</text>
>     <text x="315" y="56">y(n)</text>
>     <text x="90" y="48">Z⁻¹</text><text x="90" y="86">Z⁻¹</text>
>     <text x="90" y="124">Z⁻¹</text><text x="90" y="162">Z⁻¹</text>
>     <text x="90" y="200">Z⁻¹</text>
>     <text x="184" y="53">-0,0179</text>
>     <text x="184" y="91">-0,1737</text>
>     <text x="184" y="129">0,6667</text>
>     <text x="184" y="167">-0,1737</text>
>     <text x="184" y="205">-0,0179</text>
>     <text x="270" y="69" font-size="14">+</text>
>     <text x="270" y="107" font-size="14">+</text>
>     <text x="270" y="145" font-size="14">+</text>
>     <text x="270" y="183" font-size="14">+</text>
>   </g>
> </svg>


### Dạng 4: Tổng hợp bộ lọc số FIR bằng phương pháp lấy mẫu tần số (Loại 1 & Loại 2)

#### Đề bài

**Bài tập 5-28.** Hãy chứng minh biểu thức (5.8.3.7) trong trường hợp lấy mẫu tần số **loại 1**, $N$ chẵn, $h(n)$ đối xứng (FIR loại 2):

$$A_d(e^{j\omega}) = \frac{A_d(0)}{N}\,\frac{\sin\frac{\omega N}{2}}{\sin\frac{\omega}{2}} + \sum_{k=1}^{\frac{N}{2}-1} \frac{A_d(k)}{N}\left\{\frac{\sin\left[N\left(\frac{\omega}{2} - \frac{\pi}{N}k\right)\right]}{\sin\left(\frac{\omega}{2} - \frac{\pi}{N}k\right)} + \frac{\sin\left[N\left(\frac{\omega}{2} + \frac{\pi}{N}k\right)\right]}{\sin\left(\frac{\omega}{2} + \frac{\pi}{N}k\right)}\right\}$$

> **Question #1: Chứng minh $A_d(e^{j\omega})$ lấy mẫu loại 1 ($N$ chẵn, đối xứng)**
>
> Trình bày các bước suy ra biểu thức (5.8.3.7) từ công thức nội suy DFT loại 1.

> **Answer #1: Chứng minh $A_d(e^{j\omega})$ lấy mẫu loại 1 ($N$ chẵn, đối xứng)**
>
> Từ công thức nội suy tần số loại 1 ($\omega_k = \frac{2\pi k}{N}$) cho $H_d(e^{j\omega}) = e^{-j\omega\frac{N-1}{2}} A_d(e^{j\omega})$ với $H_d(k) = A_d(k)\,e^{-j\frac{\pi k(N-1)}{N}}$:
>
> $$A_d(e^{j\omega}) = \frac{1}{N}\sum_{k=0}^{N-1} A_d(k)\,(-1)^k\,\frac{\sin\frac{\omega N}{2}}{\sin\left(\frac{\omega}{2} - \frac{\pi k}{N}\right)}$$
>
> *(Vì $e^{-j\frac{\pi k(N-1)}{N}}\cdot e^{-j\frac{\pi k}{N}} = e^{-j\pi k} = (-1)^k$.)*
>
> Với $N$ chẵn và $h(n)$ đối xứng (FIR loại 2): $A_d\left(\frac{N}{2}\right) = 0$ (vì tại $\omega = \pi$, $A_d(e^{j\pi}) = 0$) và $A_d(N - k) = A_d(k)$ với $1 \le k \le \frac{N}{2} - 1$.
>
> Ghép từng cặp $k$ và $N - k$:
>
> - $(-1)^{N-k} = (-1)^k$ (vì $N$ chẵn).
> - $\sin\left(\frac{\omega}{2} - \frac{\pi(N - k)}{N}\right) = \sin\left(\frac{\omega}{2} - \pi + \frac{\pi k}{N}\right) = -\sin\left(\frac{\omega}{2} + \frac{\pi k}{N}\right)$.
> - Dùng đẳng thức $\text{sign}$: $(-1)^k\sin\left(\frac{\omega N}{2}\right) = \sin\left[N\left(\frac{\omega}{2} - \frac{\pi k}{N}\right)\right] = \sin\left[N\left(\frac{\omega}{2} + \frac{\pi k}{N}\right)\right]$ (chú ý ở mẫu $N - k$, dấu trừ do pha đổi thành $+$, đúng!).
>
> Cụ thể với $H_d(N - k) = A_d(k)\,e^{j\frac{\pi k(N-1)}{N}}$: $e^{j\frac{\pi k(N-1)}{N}}\cdot e^{-j\frac{\pi(N-k)}{N}} = e^{-j\pi}e^{j\pi k} = -(-1)^k$, kết hợp dấu trừ của $\sin\left(\frac{\omega}{2} - \pi + \frac{\pi k}{N}\right)$ cho dấu **$+$**:
>
> $$A_d(e^{j\omega}) = \frac{A_d(0)}{N}\,\frac{\sin\frac{\omega N}{2}}{\sin\frac{\omega}{2}} + \sum_{k=1}^{\frac{N}{2}-1} \frac{A_d(k)}{N}\left\{\frac{\sin\left[N\left(\frac{\omega}{2} - \frac{\pi}{N}k\right)\right]}{\sin\left(\frac{\omega}{2} - \frac{\pi}{N}k\right)} + \frac{\sin\left[N\left(\frac{\omega}{2} + \frac{\pi}{N}k\right)\right]}{\sin\left(\frac{\omega}{2} + \frac{\pi}{N}k\right)}\right\}$$

#### Đề bài

**Bài tập 5-29.** Hãy chứng minh biểu thức (5.8.3.9) trong trường hợp lấy mẫu tần số **loại 1**, $N$ chẵn, $h(n)$ đối xứng:

$$h_d(n) = \begin{cases} \dfrac{A(0)}{N} + \dfrac{2}{N}\displaystyle\sum_{k=1}^{\frac{N}{2}-1} (-1)^k A(k)\cos\left[\frac{\pi}{N}k(2n + 1)\right] & 0 \le n \le N - 1 \\ 0 & n \text{ còn lại} \end{cases}$$

> **Question #1: Chứng minh công thức $h_d(n)$ lấy mẫu loại 1 ($N$ chẵn, đối xứng)**
>
> Trình bày chứng minh công thức (5.8.3.9) từ $h_d(n) = IDFT[A(k)\,e^{-j\frac{\pi k(N-1)}{N}}]$.

> **Answer #1: Chứng minh công thức $h_d(n)$ lấy mẫu loại 1 ($N$ chẵn, đối xứng)**
>
> Với $N$ chẵn và $h(n)$ đối xứng (FIR loại 2): $A\left(\frac{N}{2}\right) = 0$ và $H_d(N - k) = H_d^*(k)$ ($1 \le k \le \frac{N}{2} - 1$).
>
> Tách IDFT thành số hạng $k = 0$ và $\frac{N}{2} - 1$ cặp liên hợp $(k,\; N - k)$:
>
> $$h_d(n) = \frac{A(0)}{N} + \frac{2}{N}\sum_{k=1}^{\frac{N}{2}-1} \text{Re}\left[H_d(k)\,e^{j\frac{2\pi}{N}kn}\right]$$
>
> Tính phần mũ của $H_d(k)\,e^{j\frac{2\pi}{N}kn}$:
>
> $$e^{-j\frac{\pi k(N - 1)}{N}}\,e^{j\frac{2\pi kn}{N}} = e^{-j\pi k}\,e^{j\frac{\pi k}{N}(2n + 1)} = (-1)^k\,e^{j\frac{\pi k}{N}(2n + 1)}$$
>
> Lấy phần thực (do $A(k)$ thực): $\text{Re}\left[(-1)^k A(k) e^{j\frac{\pi k}{N}(2n+1)}\right] = (-1)^k A(k)\cos\left[\frac{\pi}{N}k(2n + 1)\right]$.
>
> **Kết luận ($0 \le n \le N - 1$):**
>
> $$h_d(n) = \frac{A(0)}{N} + \frac{2}{N}\sum_{k=1}^{\frac{N}{2}-1} (-1)^k A(k)\cos\left[\frac{\pi}{N}k(2n + 1)\right]$$

#### Đề bài

**Bài tập 5-30.** Hãy tìm công thức tính $A_d(e^{j\omega})$ và $h_d(n)$ trong trường hợp **lấy mẫu tần số loại 1** ($\omega_k = \frac{2\pi k}{N}$):

- a) $N$ lẻ, $h_d(n)$ phản đối xứng (**FIR loại 3**).
- b) $N$ chẵn, $h_d(n)$ phản đối xứng (**FIR loại 4**).

> **Question #1: Câu a ($A_d(e^{j\omega})$ và $h_d(n)$ cho FIR loại 3 — lấy mẫu loại 1)**
>
> Tìm biểu thức $A_d(e^{j\omega})$ và $h_d(n)$ khi lấy mẫu tần số loại 1 với $N$ lẻ và $h_d(n)$ phản đối xứng.

> **Answer #1: Câu a ($A_d(e^{j\omega})$ và $h_d(n)$ cho FIR loại 3 — lấy mẫu loại 1)**
>
> Với FIR loại 3, $\beta = \frac{\pi}{2}$ nên $H_d(k) = j\,A_d(k)\,e^{-j\frac{\pi k(N-1)}{N}}$. Điều kiện đối xứng liên hợp $H_d(N - k) = H_d^*(k)$ kéo theo $A_d(0) = 0$ và $A_d(N - k) = -A_d(k)$.
>
> **1. Công thức $A_d(e^{j\omega})$:** ghép cặp $(k,\; N - k)$ với $1 \le k \le \frac{N-1}{2}$ (dấu giữa hai nhân tử Dirichlet là **dấu trừ** do $A_d(N - k) = -A_d(k)$):
>
> $$A_d(e^{j\omega}) = \sum_{k=1}^{\frac{N-1}{2}} \frac{A_d(k)}{N}\left\{\frac{\sin\left[N\left(\frac{\omega}{2} - \frac{\pi k}{N}\right)\right]}{\sin\left(\frac{\omega}{2} - \frac{\pi k}{N}\right)} - \frac{\sin\left[N\left(\frac{\omega}{2} + \frac{\pi k}{N}\right)\right]}{\sin\left(\frac{\omega}{2} + \frac{\pi k}{N}\right)}\right\}$$
>
> **2. Công thức $h_d(n)$ ($0 \le n \le N - 1$):** lấy phần thực của $j\,(-1)^k A(k)\,e^{j\frac{\pi k}{N}(2n+1)}$, dùng $\text{Re}[j\,e^{ju}] = -\sin u$:
>
> $$h_d(n) = \frac{2}{N}\sum_{k=1}^{\frac{N-1}{2}} (-1)^{k+1} A(k)\sin\left[\frac{\pi}{N}k(2n + 1)\right]$$

> **Question #2: Câu b ($A_d(e^{j\omega})$ và $h_d(n)$ cho FIR loại 4 — lấy mẫu loại 1)**
>
> Tìm biểu thức $A_d(e^{j\omega})$ và $h_d(n)$ khi lấy mẫu tần số loại 1 với $N$ chẵn và $h_d(n)$ phản đối xứng.

> **Answer #2: Câu b ($A_d(e^{j\omega})$ và $h_d(n)$ cho FIR loại 4 — lấy mẫu loại 1)**
>
> Với FIR loại 4 ($N$ chẵn, phản đối xứng): $A_d(0) = 0$, $A_d(N - k) = -A_d(k)$ ($1 \le k \le \frac{N}{2} - 1$), và mẫu tại $\omega = \pi$ ($k = \frac{N}{2}$) **được phép khác $0$**:
>
> $$H_d\left(\frac{N}{2}\right) = j\,A\left(\frac{N}{2}\right) e^{-j\frac{\pi(N - 1)}{2}} = (-1)^{\frac{N}{2} + 1} A\left(\frac{N}{2}\right)$$
>
> **1. Công thức $A_d(e^{j\omega})$:**
>
> $$A_d(e^{j\omega}) = \frac{A_d(N/2)}{N}\,\frac{\sin\left[N\left(\frac{\omega}{2} - \frac{\pi}{2}\right)\right]}{\sin\left(\frac{\omega}{2} - \frac{\pi}{2}\right)} + \sum_{k=1}^{\frac{N}{2}-1} \frac{A_d(k)}{N}\left\{\frac{\sin\left[N\left(\frac{\omega}{2} - \frac{\pi k}{N}\right)\right]}{\sin\left(\frac{\omega}{2} - \frac{\pi k}{N}\right)} - \frac{\sin\left[N\left(\frac{\omega}{2} + \frac{\pi k}{N}\right)\right]}{\sin\left(\frac{\omega}{2} + \frac{\pi k}{N}\right)}\right\}$$
>
> **2. Công thức $h_d(n)$ ($0 \le n \le N - 1$):** cộng thêm số hạng $k = \frac{N}{2}$ là $\frac{1}{N}H_d(N/2)e^{j\pi n} = (-1)^{\frac{N}{2} + 1 + n}\frac{A(N/2)}{N}$:
>
> $$h_d(n) = (-1)^{\frac{N}{2} + 1 + n}\frac{A(N/2)}{N} + \frac{2}{N}\sum_{k=1}^{\frac{N}{2}-1} (-1)^{k+1} A(k)\sin\left[\frac{\pi}{N}k(2n + 1)\right]$$

#### Đề bài

**Bài tập 5-31.** Hãy chứng minh biểu thức (5.8.4.7) trong trường hợp lấy mẫu tần số **loại 2** ($\omega_k = \frac{2\pi}{N}(k + \frac{1}{2})$), $N$ lẻ, $h(n)$ đối xứng *(lưu ý lỗi in trong sách: số hạng đầu bị in thiếu mẫu số $N$)*:

$$A_d(e^{j\omega}) = \frac{A_d\left(\frac{N-1}{2}\right)}{N}\,\frac{\sin\left\{N\left[\frac{\omega}{2} - \frac{\pi}{N}\left(\frac{N-1}{2} + \frac{1}{2}\right)\right]\right\}}{\sin\left[\frac{\omega}{2} - \frac{\pi}{N}\left(\frac{N-1}{2} + \frac{1}{2}\right)\right]} + \sum_{k=0}^{\frac{N-1}{2}-1} \frac{A_d(k)}{N}\left\{\frac{\sin\left\{N\left[\frac{\omega}{2} - \frac{\pi}{N}\left(k + \frac{1}{2}\right)\right]\right\}}{\sin\left[\frac{\omega}{2} - \frac{\pi}{N}\left(k + \frac{1}{2}\right)\right]} + \frac{\sin\left\{N\left[\frac{\omega}{2} + \frac{\pi}{N}\left(k + \frac{1}{2}\right)\right]\right\}}{\sin\left[\frac{\omega}{2} + \frac{\pi}{N}\left(k + \frac{1}{2}\right)\right]}\right\}$$

> **Question #1: Chứng minh $A_d(e^{j\omega})$ lấy mẫu loại 2 ($N$ lẻ, đối xứng)**
>
> Trình bày các bước rút ra biểu thức (5.8.4.7) từ (5.8.4.6).

> **Answer #1: Chứng minh $A_d(e^{j\omega})$ lấy mẫu loại 2 ($N$ lẻ, đối xứng)**
>
> Từ (5.8.4.6) với $\omega_k = \frac{2\pi}{N}(k + \frac{1}{2})$:
>
> $$A_d(e^{j\omega}) = \frac{1}{N}\sum_{k=0}^{N-1} A_d(k)\,e^{-j\pi\left(k + \frac{1}{2}\right)}\,\frac{\cos\frac{\omega N}{2}}{j\sin\left[\frac{\omega}{2} - \frac{\pi}{N}\left(k + \frac{1}{2}\right)\right]}$$
>
> Vì $e^{-j\pi\left(k + \frac{1}{2}\right)} = -j(-1)^k$ nên $\frac{-j(-1)^k}{j} = -(-1)^k = (-1)^{k+1}$.
>
> Dùng đẳng thức $(-1)^{k+1}\cos\left(\frac{\omega N}{2}\right) = \sin\left\{N\left[\frac{\omega}{2} - \frac{\pi}{N}\left(k + \frac{1}{2}\right)\right]\right\}$:
>
> $$A_d(e^{j\omega}) = \frac{1}{N}\sum_{k=0}^{N-1} A_d(k)\,\frac{\sin\left\{N\left[\frac{\omega}{2} - \frac{\pi}{N}\left(k + \frac{1}{2}\right)\right]\right\}}{\sin\left[\frac{\omega}{2} - \frac{\pi}{N}\left(k + \frac{1}{2}\right)\right]}$$
>
> Với $N$ lẻ và $h(n)$ đối xứng: $A_d(N - 1 - k) = A_d(k)$ và mẫu tâm nằm tại $k = \frac{N-1}{2}$ ($\omega_k = \pi$). Ghép các cặp $(k,\; N - 1 - k)$ với $0 \le k \le \frac{N-1}{2} - 1$ và đổi biến $\sin\left(\frac{\omega}{2} - \pi + \frac{\pi}{N}(k + \frac{1}{2})\right) = -\sin\left(\frac{\omega}{2} + \frac{\pi}{N}(k + \frac{1}{2})\right)$ (đồng thời $\sin(u - N\pi) = -\sin u$ khi $N$ lẻ nên hai dấu trừ triệt tiêu thành dấu $+$):
>
> $$A_d(e^{j\omega}) = \frac{A_d\left(\frac{N-1}{2}\right)}{N}\,\frac{\sin\left[N\left(\frac{\omega}{2} - \frac{\pi}{2}\right)\right]}{\sin\left(\frac{\omega}{2} - \frac{\pi}{2}\right)} + \sum_{k=0}^{\frac{N-1}{2}-1} \frac{A_d(k)}{N}\left\{\frac{\sin\left\{N\left[\frac{\omega}{2} - \frac{\pi}{N}\left(k + \frac{1}{2}\right)\right]\right\}}{\sin\left[\frac{\omega}{2} - \frac{\pi}{N}\left(k + \frac{1}{2}\right)\right]} + \frac{\sin\left\{N\left[\frac{\omega}{2} + \frac{\pi}{N}\left(k + \frac{1}{2}\right)\right]\right\}}{\sin\left[\frac{\omega}{2} + \frac{\pi}{N}\left(k + \frac{1}{2}\right)\right]}\right\}$$

#### Đề bài

**Bài tập 5-32.** Hãy chứng minh biểu thức (5.8.4.9) trong trường hợp lấy mẫu tần số **loại 2**, $N$ lẻ, $h(n)$ đối xứng:

$$h_d(n) = (-1)^{\frac{N-1}{2} + n}\,\frac{A\left(\frac{N-1}{2}\right)}{N} + \frac{2}{N}\sum_{k=0}^{\frac{N-1}{2}-1} (-1)^k A(k)\sin\left[\frac{\pi}{N}\left(k + \frac{1}{2}\right)(2n + 1)\right]$$

> **Question #1: Chứng minh công thức $h_d(n)$ lấy mẫu loại 2 ($N$ lẻ, đối xứng)**
>
> Trình bày các bước chứng minh (5.8.4.9) từ biến đổi MDFT ngược (5.8.4.1).

> **Answer #1: Chứng minh công thức $h_d(n)$ lấy mẫu loại 2 ($N$ lẻ, đối xứng)**
>
> Từ MDFT ngược (5.8.4.1) với $H_d(k) = A(k)\,e^{-j\frac{\pi}{N}\left(k + \frac{1}{2}\right)(N - 1)}$:
>
> $$h_d(n) = \frac{1}{N}\sum_{k=0}^{N-1} A(k)\,e^{-j\frac{\pi}{N}\left(k + \frac{1}{2}\right)(N - 1)}\,e^{j\frac{2\pi}{N}\left(k + \frac{1}{2}\right)n} = \frac{1}{N}\sum_{k=0}^{N-1} A(k)\,e^{-j\pi\left(k + \frac{1}{2}\right)}\,e^{j\frac{\pi}{N}\left(k + \frac{1}{2}\right)(2n + 1)}$$
>
> Do $e^{-j\pi(k + \frac{1}{2})} = -j(-1)^k$ và với $N$ lẻ ta tách mẫu tâm $k = \frac{N-1}{2}$ (có $\omega_k = \pi$):
>
> - **Số hạng tâm ($k = \frac{N-1}{2}$):** $e^{-j\frac{\pi(N-1)}{2}}\,e^{j\pi n} = (-1)^{\frac{N-1}{2} + n}$ (vì $N - 1$ chẵn), cho $(-1)^{\frac{N-1}{2} + n}\,\dfrac{A((N-1)/2)}{N}$.
> - **Các cặp liên hợp $(k,\; N - 1 - k)$ với $0 \le k \le \frac{N-1}{2} - 1$:** lấy $2\,\text{Re}[\cdot]$ và dùng $\text{Re}[-j\,e^{ju}] = +\sin u$:
>
> $$\frac{2}{N}\sum_{k=0}^{\frac{N-1}{2}-1} (-1)^k A(k)\sin\left[\frac{\pi}{N}\left(k + \frac{1}{2}\right)(2n + 1)\right]$$
>
> Cộng hai phần lại ta thu được đúng biểu thức (5.8.4.9).

#### Đề bài

**Bài tập 5-33.** Hãy chứng minh biểu thức (5.8.4.11) trong trường hợp lấy mẫu tần số **loại 2**, $N$ chẵn, $h(n)$ đối xứng *(lưu ý lỗi in trong sách: cận trên của tổng ghi $\frac{N-1}{2} - 1$ thay vì $\frac{N}{2} - 1$)*:

$$A_d(e^{j\omega}) = \sum_{k=0}^{\frac{N}{2}-1} \frac{A_d(k)}{N}\left\{\frac{\sin\left\{N\left[\frac{\omega}{2} - \frac{\pi}{N}\left(k + \frac{1}{2}\right)\right]\right\}}{\sin\left[\frac{\omega}{2} - \frac{\pi}{N}\left(k + \frac{1}{2}\right)\right]} + \frac{\sin\left\{N\left[\frac{\omega}{2} + \frac{\pi}{N}\left(k + \frac{1}{2}\right)\right]\right\}}{\sin\left[\frac{\omega}{2} + \frac{\pi}{N}\left(k + \frac{1}{2}\right)\right]}\right\}$$

> **Question #1: Chứng minh $A_d(e^{j\omega})$ lấy mẫu loại 2 ($N$ chẵn, đối xứng)**
>
> Trình bày chứng minh (5.8.4.11) khi $N$ chẵn và $h(n)$ đối xứng (FIR loại 2).

> **Answer #1: Chứng minh $A_d(e^{j\omega})$ lấy mẫu loại 2 ($N$ chẵn, đối xứng)**
>
> Với $N$ chẵn, mọi điểm mẫu $\omega_k = \frac{2\pi}{N}(k + \frac{1}{2})$ ($0 \le k \le N - 1$) đều không rơi vào $0$ hay $\pi$ nên chia thành đúng $\frac{N}{2}$ cặp đối xứng $(k,\; N - 1 - k)$ với $0 \le k \le \frac{N}{2} - 1$.
>
> Theo biến đổi giống BT 5-31, mỗi chỉ số $k$ đóng góp:
>
> $$\frac{A_d(k)}{N}\,\frac{\sin\left\{N\left[\frac{\omega}{2} - \frac{\pi}{N}\left(k + \frac{1}{2}\right)\right]\right\}}{\sin\left[\frac{\omega}{2} - \frac{\pi}{N}\left(k + \frac{1}{2}\right)\right]}$$
>
> Với FIR loại 2 ($N$ chẵn, đối xứng): khi $k' = N - 1 - k$, $A_d(k') = A_d(k)$, tử số $\sin(u - N\pi) = +\sin u$ (vì $N$ chẵn) và $e^{-j\pi(k'+\frac{1}{2})} = -e^{-j\pi(k+\frac{1}{2})}$ (cho dấu $-$), kết hợp mẫu số $\sin\left(\frac{\omega}{2} - \pi + \frac{\pi}{N}(k+\frac{1}{2})\right) = -\sin\left(\frac{\omega}{2} + \frac{\pi}{N}(k+\frac{1}{2})\right)$ (thêm 1 dấu $-$ nữa $\implies$ thành dấu $+$).
>
> Ghép $\frac{N}{2}$ cặp lại thu được đúng biểu thức (5.8.4.11) với $k$ chạy từ $0$ đến $\frac{N}{2} - 1$.

#### Đề bài

**Bài tập 5-34.** Hãy chứng minh biểu thức (5.8.4.14) trong trường hợp lấy mẫu tần số **loại 2**, $N$ chẵn, $h(n)$ đối xứng:

$$h_d(n) = \frac{2}{N}\sum_{k=0}^{\frac{N}{2}-1} (-1)^k A(k)\sin\left[\frac{\pi}{N}\left(k + \frac{1}{2}\right)(2n + 1)\right] \qquad (0 \le n \le N - 1)$$

> **Question #1: Chứng minh công thức $h_d(n)$ lấy mẫu loại 2 ($N$ chẵn, đối xứng)**
>
> Trình bày chứng minh (5.8.4.14) từ biến đổi MDFT ngược (5.8.4.1).

> **Answer #1: Chứng minh công thức $h_d(n)$ lấy mẫu loại 2 ($N$ chẵn, đối xứng)**
>
> Vì $N$ chẵn nên không có mẫu tâm tại $\omega = \pi$; ta ghép đủ $\frac{N}{2}$ cặp liên hợp phức $H_d(N - 1 - k) = H_d^*(k)$ ($0 \le k \le \frac{N}{2} - 1$):
>
> $$h_d(n) = \frac{2}{N}\sum_{k=0}^{\frac{N}{2}-1} \text{Re}\left[H_d(k)\,e^{j\frac{2\pi}{N}\left(k + \frac{1}{2}\right)n}\right]$$
>
> Thay $H_d(k) = A(k)\,e^{-j\frac{\pi}{N}\left(k + \frac{1}{2}\right)(N - 1)}$:
>
> $$H_d(k)\,e^{j\frac{2\pi}{N}\left(k + \frac{1}{2}\right)n} = A(k)\,e^{-j\pi\left(k + \frac{1}{2}\right)}\,e^{j\frac{\pi}{N}\left(k + \frac{1}{2}\right)(2n + 1)} = -j(-1)^k A(k)\,e^{j\frac{\pi}{N}\left(k + \frac{1}{2}\right)(2n + 1)}$$
>
> Lấy phần thực ($\text{Re}[-j\,e^{ju}] = \sin u$), ta thu được:
>
> $$h_d(n) = \frac{2}{N}\sum_{k=0}^{\frac{N}{2}-1} (-1)^k A(k)\sin\left[\frac{\pi}{N}\left(k + \frac{1}{2}\right)(2n + 1)\right]$$

#### Đề bài

**Bài tập 5-35.** Hãy tìm công thức tính $A_d(e^{j\omega})$ và $h_d(n)$ trong trường hợp **lấy mẫu tần số loại 2** ($\omega_k = \frac{2\pi}{N}(k + \frac{1}{2})$):

- a) $N$ lẻ, $h_d(n)$ phản đối xứng (**FIR loại 3**).
- b) $N$ chẵn, $h_d(n)$ phản đối xứng (**FIR loại 4**).

> **Question #1: Câu a ($A_d(e^{j\omega})$ và $h_d(n)$ cho FIR loại 3 — lấy mẫu loại 2)**
>
> Tìm biểu thức $A_d(e^{j\omega})$ và $h_d(n)$ khi lấy mẫu tần số loại 2 với $N$ lẻ và $h_d(n)$ phản đối xứng.

> **Answer #1: Câu a ($A_d(e^{j\omega})$ và $h_d(n)$ cho FIR loại 3 — lấy mẫu loại 2)**
>
> Với FIR loại 3: $\beta = \frac{\pi}{2}$ nên $H_d(k) = j\,A(k)\,e^{-j\frac{\pi}{N}\left(k + \frac{1}{2}\right)(N - 1)}$. Điều kiện đối xứng liên hợp kéo theo $A_d(N - 1 - k) = -A_d(k)$ và tại mẫu tâm $k = \frac{N-1}{2}$ ($\omega_k = \pi$) ta có $A_d\left(\frac{N-1}{2}\right) = 0$.
>
> **1. Công thức $A_d(e^{j\omega})$:** ghép cặp $(k,\; N - 1 - k)$ với dấu trừ giữa hai nhân tử Dirichlet:
>
> $$A_d(e^{j\omega}) = \sum_{k=0}^{\frac{N-1}{2}-1} \frac{A_d(k)}{N}\left\{\frac{\sin\left\{N\left[\frac{\omega}{2} - \frac{\pi}{N}\left(k + \frac{1}{2}\right)\right]\right\}}{\sin\left[\frac{\omega}{2} - \frac{\pi}{N}\left(k + \frac{1}{2}\right)\right]} - \frac{\sin\left\{N\left[\frac{\omega}{2} + \frac{\pi}{N}\left(k + \frac{1}{2}\right)\right]\right\}}{\sin\left[\frac{\omega}{2} + \frac{\pi}{N}\left(k + \frac{1}{2}\right)\right]}\right\}$$
>
> **2. Công thức $h_d(n)$ ($0 \le n \le N - 1$):** do $j\cdot(-j(-1)^k) = (-1)^k$ (thực), lấy phần thực cho $\cos$:
>
> $$h_d(n) = \frac{2}{N}\sum_{k=0}^{\frac{N-1}{2}-1} (-1)^k A(k)\cos\left[\frac{\pi}{N}\left(k + \frac{1}{2}\right)(2n + 1)\right]$$

> **Question #2: Câu b ($A_d(e^{j\omega})$ và $h_d(n)$ cho FIR loại 4 — lấy mẫu loại 2)**
>
> Tìm biểu thức $A_d(e^{j\omega})$ và $h_d(n)$ khi lấy mẫu tần số loại 2 với $N$ chẵn và $h_d(n)$ phản đối xứng.

> **Answer #2: Câu b ($A_d(e^{j\omega})$ và $h_d(n)$ cho FIR loại 4 — lấy mẫu loại 2)**
>
> Với $N$ chẵn không có mẫu tâm tại $\omega = \pi$; có đúng $\frac{N}{2}$ cặp $(k,\; N - 1 - k)$ với $0 \le k \le \frac{N}{2} - 1$ và $A_d(N - 1 - k) = -A_d(k)$.
>
> **1. Công thức $A_d(e^{j\omega})$:**
>
> $$A_d(e^{j\omega}) = \sum_{k=0}^{\frac{N}{2}-1} \frac{A_d(k)}{N}\left\{\frac{\sin\left\{N\left[\frac{\omega}{2} - \frac{\pi}{N}\left(k + \frac{1}{2}\right)\right]\right\}}{\sin\left[\frac{\omega}{2} - \frac{\pi}{N}\left(k + \frac{1}{2}\right)\right]} - \frac{\sin\left\{N\left[\frac{\omega}{2} + \frac{\pi}{N}\left(k + \frac{1}{2}\right)\right]\right\}}{\sin\left[\frac{\omega}{2} + \frac{\pi}{N}\left(k + \frac{1}{2}\right)\right]}\right\}$$
>
> **2. Công thức $h_d(n)$ ($0 \le n \le N - 1$):**
>
> $$h_d(n) = \frac{2}{N}\sum_{k=0}^{\frac{N}{2}-1} (-1)^k A(k)\cos\left[\frac{\pi}{N}\left(k + \frac{1}{2}\right)(2n + 1)\right]$$


#### Đề bài

**Bài tập 5-36.** Hãy tổng hợp bộ lọc số **thông cao** FIR pha tuyến tính với $N = 9$, $\omega_c = \dfrac{\pi}{3}$, dùng phương pháp **lấy mẫu tần số loại 1** ($\omega_k = \frac{2\pi k}{9}$).

> **Question #1: Tổng hợp bộ lọc thông cao FIR ($N = 9, \omega_c = \frac{\pi}{3}$, lấy mẫu loại 1)**
>
> Xác định các mẫu biên độ $A(k)$ và tính đáp ứng xung $h_d(n)$ ($0 \le n \le 8$).

> **Answer #1: Tổng hợp bộ lọc thông cao FIR ($N = 9, \omega_c = \frac{\pi}{3}$, lấy mẫu loại 1)**
>
> Các điểm lấy mẫu loại 1 trên $[0, \pi]$ là $\omega_k = \dfrac{2\pi k}{9}$ ($k = 0, 1, 2, 3, 4$):
>
> - $k = 0$: $0 < \frac{\pi}{3} \implies A(0) = 0$
> - $k = 1$: $\frac{2\pi}{9} < \frac{\pi}{3} \implies A(1) = 0$
> - $k = 2$: $\frac{4\pi}{9} > \frac{\pi}{3} \implies A(2) = 1$
> - $k = 3$: $\frac{6\pi}{9} > \frac{\pi}{3} \implies A(3) = 1$
> - $k = 4$: $\frac{8\pi}{9} > \frac{\pi}{3} \implies A(4) = 1$
>
> Áp dụng công thức (5.8.3.6) cho $N = 9$ lẻ, đối xứng:
>
> $$h_d(n) = \frac{2}{9}\left[\cos\frac{2\pi(2n+1)}{9} - \cos\frac{3\pi(2n+1)}{9} + \cos\frac{4\pi(2n+1)}{9}\right]$$
>
> Giá trị đối xứng $h_d(n) = h_d(8 - n)$:
>
> | $n$ | $4$ | $3, 5$ | $2, 6$ | $1, 7$ | $0, 8$ |
> |---|---|---|---|---|---|
> | $h_d(n)$ | $\frac{2}{3} \approx 0{,}6667$ | $-0{,}2813$ | $-0{,}1497$ | $0$ | $0{,}0977$ |

#### Đề bài

**Bài tập 5-37.** Hãy tổng hợp bộ lọc số **thông cao** FIR pha tuyến tính với $N = 9$, $\omega_c = \dfrac{\pi}{3}$, dùng phương pháp **lấy mẫu tần số loại 1** với sự điều chỉnh một giá trị của $A(k)$ trong dải quá độ bằng $0{,}5$.

> **Question #1: Tổng hợp bộ lọc thông cao có mẫu quá độ $0{,}5$ (BT 5-37)**
>
> Trình bày đáp ứng xung $h_d(n)$ khi chèn mẫu quá độ $0{,}5$ tại $k = 1$ (hoặc tại $k = 2$, do $\omega_c = \frac{3\pi}{9}$ nằm đúng giữa $\omega_1 = \frac{2\pi}{9}$ và $\omega_2 = \frac{4\pi}{9}$).

> **Answer #1: Tổng hợp bộ lọc thông cao có mẫu quá độ $0{,}5$ (BT 5-37)**
>
> Do $\omega_c = \frac{\pi}{3} = \frac{3\pi}{9}$ cách đều $\omega_1 = \frac{2\pi}{9}$ và $\omega_2 = \frac{4\pi}{9}$ một khoảng $\frac{\pi}{9}$, ta áp dụng công thức (5.8.3.6) với hai phương án đặt mẫu quá độ:
>
> - **Phương án 1 — đặt $A(1) = 0{,}5$** ($A = \{0,\; 0{,}5,\; 1,\; 1,\; 1\}$):
>
> | $n$ | $4$ | $3, 5$ | $2, 6$ | $1, 7$ | $0, 8$ |
> |---|---|---|---|---|---|
> | $h_d(n)$ | $\frac{7}{9} \approx 0{,}7778$ | $-0{,}1962$ | $-0{,}1304$ | $-0{,}0556$ | $-0{,}0067$ |
>
> - **Phương án 2 — đặt $A(2) = 0{,}5$** ($A = \{0,\; 0,\; 0{,}5,\; 1,\; 1\}$):
>
> | $n$ | $4$ | $3, 5$ | $2, 6$ | $1, 7$ | $0, 8$ |
> |---|---|---|---|---|---|
> | $h_d(n)$ | $\frac{5}{9} \approx 0{,}5556$ | $-0{,}3006$ | $-0{,}0453$ | $0{,}0556$ | $0{,}0126$ |
>
> *(Cả hai đều có đối xứng $h_d(n) = h_d(8 - n)$ và giúp làm mượt chuyển tiếp, giảm gợn sóng dải chắn so với BT 5-36.)*

#### Đề bài

**Bài tập 5-38.** Hãy tổng hợp bộ lọc số **thông dải** FIR pha tuyến tính với $N = 10$, $\omega_{c1} = \dfrac{\pi}{4}$, $\omega_{c2} = \dfrac{3\pi}{4}$, dùng phương pháp **lấy mẫu tần số loại 1** ($\omega_k = \frac{\pi k}{5}$).

> **Question #1: Tổng hợp bộ lọc thông dải FIR ($N = 10, \omega_{c1} = \frac{\pi}{4}, \omega_{c2} = \frac{3\pi}{4}$, lấy mẫu loại 1)**
>
> Xác định các mẫu biên độ $A(k)$ và tính đáp ứng xung $h_d(n)$ ($0 \le n \le 9$).

> **Answer #1: Tổng hợp bộ lọc thông dải FIR ($N = 10, \omega_{c1} = \frac{\pi}{4}, \omega_{c2} = \frac{3\pi}{4}$, lấy mẫu loại 1)**
>
> Các điểm lấy mẫu loại 1 trên $[0, \pi]$ là $\omega_k = \dfrac{\pi k}{5}$ ($k = 0 \dots 5$):
>
> - $k = 0$ ($0$), $k = 1$ ($0{,}2\pi < 0{,}25\pi$), $k = 4$ ($0{,}8\pi > 0{,}75\pi$): $A(0) = A(1) = A(4) = 0$.
> - $k = 5$ ($\pi$): bắt buộc $A(5) = 0$ đối với FIR loại 2 ($N$ chẵn, đối xứng).
> - $k = 2$ ($0{,}4\pi \in [0{,}25\pi, 0{,}75\pi]$), $k = 3$ ($0{,}6\pi \in [0{,}25\pi, 0{,}75\pi]$): $A(2) = A(3) = 1$.
>
> Áp dụng công thức (5.8.3.9) (BT 5-29):
>
> $$h_d(n) = \frac{2}{10}\left[\cos\frac{2\pi(2n+1)}{10} - \cos\frac{3\pi(2n+1)}{10}\right] = \frac{1}{5}\left[\cos\frac{\pi(2n+1)}{5} - \cos\frac{3\pi(2n+1)}{10}\right]$$
>
> Giá trị đối xứng $h_d(n) = h_d(9 - n)$:
>
> | $n$ | $4, 5$ | $3, 6$ | $2, 7$ | $1, 8$ | $0, 9$ |
> |---|---|---|---|---|---|
> | $h_d(n)$ | $0{,}2794$ | $-0{,}2520$ | $-0{,}2000$ | $0{,}1284$ | $0{,}0442$ |

#### Đề bài

**Bài tập 5-39.** Hãy tổng hợp bộ lọc số **chắn dải** FIR pha tuyến tính với $N = 7$, $\omega_{c1} = \dfrac{\pi}{3}$, $\omega_{c2} = \dfrac{\pi}{2}$, dùng phương pháp **lấy mẫu tần số loại 1** ($\omega_k = \frac{2\pi k}{7}$).

> **Question #1: Phân tích trường hợp lấy mẫu loại 1 với $N = 7$ cho bộ lọc chắn dải $\left[\frac{\pi}{3}, \frac{\pi}{2}\right]$**
>
> Kiểm tra vị trí các điểm lấy mẫu $\omega_k = \frac{2\pi k}{7}$, suy ra $h_d(n)$ và nêu nhận xét kỹ thuật quan trọng.

> **Answer #1: Phân tích trường hợp lấy mẫu loại 1 với $N = 7$ cho bộ lọc chắn dải $\left[\frac{\pi}{3}, \frac{\pi}{2}\right]$**
>
> Các điểm lấy mẫu loại 1 với $N = 7$ trên $[0, \pi]$ là:
>
> - $k = 0$: $\omega_0 = 0 < \frac{\pi}{3} \implies A(0) = 1$
> - $k = 1$: $\omega_1 = \frac{2\pi}{7} \approx 0{,}2857\pi < 0{,}3333\pi \implies A(1) = 1$
> - $k = 2$: $\omega_2 = \frac{4\pi}{7} \approx 0{,}5714\pi > 0{,}5000\pi \implies A(2) = 1$
> - $k = 3$: $\omega_3 = \frac{6\pi}{7} \approx 0{,}8571\pi > 0{,}5000\pi \implies A(3) = 1$
>
> **Kết quả:** do mọi mẫu đều bằng $1$, công thức (5.8.3.6) cho:
>
> $$h_d(n) = \delta(n - 3) \qquad (\text{tức } h_d(3) = 1,\; h_d(n) = 0 \text{ với } n \ne 3)$$
>
> **Nhận xét quan trọng:** bước lấy mẫu $\Delta\omega = \frac{2\pi}{7} \approx 0{,}2857\pi$ **lớn hơn** bề rộng dải chắn $\omega_{c2} - \omega_{c1} = \frac{\pi}{6} \approx 0{,}1667\pi$, nên **không có điểm mẫu nào rơi vào dải chắn $[\frac{\pi}{3}, \frac{\pi}{2}]$** — bộ lọc suy biến thành khâu trễ toàn thông! Để khắc phục, cần **tăng $N$** (ít nhất $N \ge 13$ để $\Delta\omega \le \frac{\pi}{6}$) hoặc chuyển sang **lấy mẫu loại 2** (như BT 5-43 có mẫu $\omega_1 = \frac{3\pi}{7} \in [\frac{\pi}{3}, \frac{\pi}{2}]$).

#### Đề bài

**Bài tập 5-40.** Hãy tổng hợp bộ lọc số **thông thấp** FIR pha tuyến tính với $N = 7$, $\omega_c = \dfrac{\pi}{3}$, dùng phương pháp **lấy mẫu tần số loại 2** ($\omega_k = \frac{2\pi}{7}(k + \frac{1}{2})$).

> **Question #1: Tổng hợp bộ lọc thông thấp FIR ($N = 7, \omega_c = \frac{\pi}{3}$, lấy mẫu loại 2)**
>
> Xác định các mẫu biên độ $A(k)$ và tính đáp ứng xung $h_d(n)$ ($0 \le n \le 6$).

> **Answer #1: Tổng hợp bộ lọc thông thấp FIR ($N = 7, \omega_c = \frac{\pi}{3}$, lấy mẫu loại 2)**
>
> Các điểm lấy mẫu loại 2 trên $[0, \pi]$ là $\omega_k = \dfrac{(2k + 1)\pi}{7}$ ($k = 0, 1, 2, 3$):
>
> - $k = 0$: $\omega_0 = \frac{\pi}{7} \approx 0{,}1429\pi < \frac{\pi}{3} \implies A(0) = 1$
> - $k = 1, 2, 3$: $\omega_k = \frac{3\pi}{7}, \frac{5\pi}{7}, \pi > \frac{\pi}{3} \implies A(1) = A(2) = A(3) = 0$
>
> Áp dụng công thức (5.8.4.9) (BT 5-32) với $N = 7$ (chỉ còn $k = 0$):
>
> $$h_d(n) = \frac{2}{7}\sin\left[\frac{\pi}{14}(2n + 1)\right] \qquad (0 \le n \le 6)$$
>
> Giá trị đối xứng $h_d(n) = h_d(6 - n)$:
>
> | $n$ | $3$ | $2, 4$ | $1, 5$ | $0, 6$ |
> |---|---|---|---|---|
> | $h_d(n)$ | $\frac{2}{7} \approx 0{,}2857$ | $0{,}2574$ | $0{,}1781$ | $0{,}0636$ |

#### Đề bài

**Bài tập 5-41.** Hãy tổng hợp bộ lọc số **thông cao** FIR pha tuyến tính với $N = 9$, $\omega_c = \dfrac{\pi}{4}$, dùng phương pháp **lấy mẫu tần số loại 2** ($\omega_k = \frac{(2k + 1)\pi}{9}$).

> **Question #1: Tổng hợp bộ lọc thông cao FIR ($N = 9, \omega_c = \frac{\pi}{4}$, lấy mẫu loại 2)**
>
> Xác định các mẫu biên độ $A(k)$ và tính đáp ứng xung $h_d(n)$ ($0 \le n \le 8$).

> **Answer #1: Tổng hợp bộ lọc thông cao FIR ($N = 9, \omega_c = \frac{\pi}{4}$, lấy mẫu loại 2)**
>
> Các điểm lấy mẫu loại 2 trên $[0, \pi]$ là $\omega_k = \dfrac{(2k + 1)\pi}{9}$ ($k = 0, 1, 2, 3, 4$):
>
> - $k = 0$: $\omega_0 = \frac{\pi}{9} \approx 0{,}1111\pi < \frac{\pi}{4} \implies A(0) = 0$
> - $k = 1, 2, 3, 4$: $\omega_k = \frac{\pi}{3}, \frac{5\pi}{9}, \frac{7\pi}{9}, \pi > \frac{\pi}{4} \implies A(1) = A(2) = A(3) = A(4) = 1$
>
> Dùng quan hệ bù $h_d(n) = \delta(n - 4) - h_{LP}(n)$ với $h_{LP}(n) = \frac{2}{9}\sin\left[\frac{\pi}{18}(2n + 1)\right]$ (tức $A_{LP} = \{1, 0, 0, 0, 0\}$):
>
> $$h_d(n) = \delta(n - 4) - \frac{2}{9}\sin\left[\frac{\pi}{18}(2n + 1)\right]$$
>
> Giá trị đối xứng $h_d(n) = h_d(8 - n)$:
>
> | $n$ | $4$ | $3, 5$ | $2, 6$ | $1, 7$ | $0, 8$ |
> |---|---|---|---|---|---|
> | $h_d(n)$ | $\frac{7}{9} \approx 0{,}7778$ | $-0{,}2088$ | $-0{,}1702$ | $-\frac{1}{9} \approx -0{,}1111$ | $-0{,}0386$ |

#### Đề bài

**Bài tập 5-42.** Hãy tổng hợp bộ lọc số **thông dải** FIR pha tuyến tính với $N = 9$, $\omega_{c1} = \dfrac{\pi}{4}$, $\omega_{c2} = \dfrac{\pi}{2}$, dùng phương pháp **lấy mẫu tần số loại 2** ($\omega_k = \frac{(2k + 1)\pi}{9}$).

> **Question #1: Tổng hợp bộ lọc thông dải FIR ($N = 9, \omega_{c1} = \frac{\pi}{4}, \omega_{c2} = \frac{\pi}{2}$, lấy mẫu loại 2)**
>
> Xác định các mẫu biên độ $A(k)$ và tính đáp ứng xung $h_d(n)$ ($0 \le n \le 8$).

> **Answer #1: Tổng hợp bộ lọc thông dải FIR ($N = 9, \omega_{c1} = \frac{\pi}{4}, \omega_{c2} = \frac{\pi}{2}$, lấy mẫu loại 2)**
>
> Các điểm lấy mẫu loại 2 trên $[0, \pi]$ là $\omega_k = \dfrac{(2k + 1)\pi}{9}$ ($k = 0 \dots 4$):
>
> - $k = 0$ ($\frac{\pi}{9} < \frac{\pi}{4}$): $A(0) = 0$
> - $k = 1$ ($\frac{3\pi}{9} = \frac{\pi}{3} \in [\frac{\pi}{4}, \frac{\pi}{2}]$): $A(1) = 1$
> - $k = 2, 3, 4$ ($\frac{5\pi}{9}, \frac{7\pi}{9}, \pi > \frac{\pi}{2}$): $A(2) = A(3) = A(4) = 0$
>
> Áp dụng công thức (5.8.4.9) (chỉ còn $k = 1$):
>
> $$h_d(n) = -\frac{2}{9}\sin\left[\frac{\pi}{6}(2n + 1)\right] \qquad (0 \le n \le 8)$$
>
> Giá trị đối xứng $h_d(n) = h_d(8 - n)$:
>
> | $n$ | $4$ | $3, 5$ | $2, 6$ | $1, 7$ | $0, 8$ |
> |---|---|---|---|---|---|
> | $h_d(n)$ | $\frac{2}{9} \approx 0{,}2222$ | $\frac{1}{9} \approx 0{,}1111$ | $-\frac{1}{9} \approx -0{,}1111$ | $-\frac{2}{9} \approx -0{,}2222$ | $-\frac{1}{9} \approx -0{,}1111$ |

#### Đề bài

**Bài tập 5-43.** Hãy tổng hợp bộ lọc số **chắn dải** FIR pha tuyến tính với $N = 7$, $\omega_{c1} = \dfrac{\pi}{4}$, $\omega_{c2} = \dfrac{\pi}{2}$, dùng phương pháp **lấy mẫu tần số loại 2** ($\omega_k = \frac{(2k + 1)\pi}{7}$).

> **Question #1: Tổng hợp bộ lọc chắn dải FIR ($N = 7, \omega_{c1} = \frac{\pi}{4}, \omega_{c2} = \frac{\pi}{2}$, lấy mẫu loại 2)**
>
> Xác định các mẫu biên độ $A(k)$ và tính đáp ứng xung $h_d(n)$ ($0 \le n \le 6$).

> **Answer #1: Tổng hợp bộ lọc chắn dải FIR ($N = 7, \omega_{c1} = \frac{\pi}{4}, \omega_{c2} = \frac{\pi}{2}$, lấy mẫu loại 2)**
>
> Các điểm lấy mẫu loại 2 trên $[0, \pi]$ là $\omega_k = \dfrac{(2k + 1)\pi}{7}$ ($k = 0, 1, 2, 3$):
>
> - $k = 0$ ($\frac{\pi}{7} \approx 0{,}1429\pi < \frac{\pi}{4}$): $A(0) = 1$
> - $k = 1$ ($\frac{3\pi}{7} \approx 0{,}4286\pi \in [\frac{\pi}{4}, \frac{\pi}{2}]$): $A(1) = 0$
> - $k = 2$ ($\frac{5\pi}{7} \approx 0{,}7143\pi > \frac{\pi}{2}$): $A(2) = 1$
> - $k = 3$ ($\pi > \frac{\pi}{2}$): $A(3) = 1$
>
> Dùng quan hệ bù $h_d(n) = \delta(n - 3) - h_{BPF}(n)$ (trong đó $A_{BPF}$ chỉ có $A(1) = 1$):
>
> $$h_d(n) = \delta(n - 3) + \frac{2}{7}\sin\left[\frac{3\pi}{14}(2n + 1)\right]$$
>
> Giá trị đối xứng $h_d(n) = h_d(6 - n)$:
>
> | $n$ | $3$ | $2, 4$ | $1, 5$ | $0, 6$ |
> |---|---|---|---|---|
> | $h_d(n)$ | $\frac{5}{7} \approx 0{,}7143$ | $-0{,}0636$ | $0{,}2574$ | $0{,}1781$ |


### Dạng 5: Phương pháp lặp tối ưu Chebyshev (thuật toán Remez)

#### Đề bài

**Bài tập 5-44.** Hãy chứng minh quan hệ giữa các hệ số $b'(n)$ và $b(n)$ trong biểu thức (5.9.1.3) (FIR loại 2, $N$ chẵn, đối xứng):

- $b(1) = b'(0) + \dfrac{1}{2}b'(1)$
- $b(i) = \dfrac{1}{2}\left[b'(i - 1) + b'(i)\right]$ với $i = 2, 3, \dots, \left(\dfrac{N}{2} - 1\right)$
- $b\left(\dfrac{N}{2}\right) = \dfrac{1}{2}b'\left(\dfrac{N}{2} - 1\right)$

> **Question #1: Chứng minh quan hệ $b(i)$ theo $b'(n)$ cho FIR loại 2**
>
> Xuất phát từ $\sum_{n=1}^{N/2} b(n)\cos\left[\omega(n - \frac{1}{2})\right] = \cos\left(\frac{\omega}{2}\right)\sum_{n=0}^{\frac{N}{2}-1} b'(n)\cos(\omega n)$, chứng minh các công thức (5.9.1.3).

> **Answer #1: Chứng minh quan hệ $b(i)$ theo $b'(n)$ cho FIR loại 2**
>
> Đặt $K = \dfrac{N}{2}$. Khai triển vế phải bằng công thức tích thành tổng $\cos A\cos B = \frac{1}{2}[\cos(A + B) + \cos(A - B)]$:
>
> $$\begin{aligned} \cos\left(\frac{\omega}{2}\right)\sum_{n=0}^{K-1} b'(n)\cos(\omega n) &= b'(0)\cos\left(\frac{\omega}{2}\right) + \frac{1}{2}\sum_{n=1}^{K-1} b'(n)\left\{\cos\left[\omega\left(n + \frac{1}{2}\right)\right] + \cos\left[\omega\left(n - \frac{1}{2}\right)\right]\right\} \end{aligned}$$
>
> Tách thành hai tổng theo $\cos\left[\omega\left(i - \frac{1}{2}\right)\right]$ (ở tổng thứ nhất đổi biến $i = n + 1 \implies i = 2 \dots K$; ở tổng thứ hai giữ $i = n \implies i = 1 \dots K - 1$):
>
> $$= b'(0)\cos\left(\frac{\omega}{2}\right) + \frac{1}{2}\sum_{i=2}^{K} b'(i - 1)\cos\left[\omega\left(i - \frac{1}{2}\right)\right] + \frac{1}{2}\sum_{i=1}^{K-1} b'(i)\cos\left[\omega\left(i - \frac{1}{2}\right)\right]$$
>
> Đồng nhất hệ số của $\cos\left[\omega\left(i - \frac{1}{2}\right)\right]$ với vế trái $\sum_{i=1}^{K} b(i)\cos\left[\omega\left(i - \frac{1}{2}\right)\right]$:
>
> - $i = 1$: $b(1) = b'(0) + \dfrac{1}{2}b'(1)$
> - $2 \le i \le K - 1$: $b(i) = \dfrac{1}{2}\left[b'(i - 1) + b'(i)\right]$
> - $i = K = \dfrac{N}{2}$: $b\left(\dfrac{N}{2}\right) = \dfrac{1}{2}b'\left(\dfrac{N}{2} - 1\right)$

#### Đề bài

**Bài tập 5-45.** Hãy chứng minh quan hệ giữa các hệ số $c'(n)$ và $c(n)$ trong biểu thức (5.9.1.4) (FIR loại 3, $N$ lẻ, phản đối xứng):

- $c(1) = c'(0) - \dfrac{1}{2}c'(2)$
- $c(i) = \dfrac{1}{2}\left[c'(i - 1) - c'(i + 1)\right]$ với $i = 2, 3, \dots, \left(\dfrac{N - 1}{2} - 2\right)$
- $c\left(\dfrac{N - 1}{2} - 1\right) = \dfrac{1}{2}c'\left(\dfrac{N - 1}{2} - 2\right)$
- $c\left(\dfrac{N - 1}{2}\right) = \dfrac{1}{2}c'\left(\dfrac{N - 1}{2} - 1\right)$

> **Question #1: Chứng minh quan hệ $c(i)$ theo $c'(n)$ cho FIR loại 3**
>
> Xuất phát từ $\sum_{n=1}^{\frac{N-1}{2}} c(n)\sin(\omega n) = \sin\omega\sum_{n=0}^{\frac{N-1}{2}-1} c'(n)\cos(\omega n)$, chứng minh các công thức (5.9.1.4).

> **Answer #1: Chứng minh quan hệ $c(i)$ theo $c'(n)$ cho FIR loại 3**
>
> Đặt $M = \dfrac{N - 1}{2}$. Khai triển vế phải bằng công thức $\sin A\cos B = \frac{1}{2}[\sin(A + B) + \sin(A - B)]$:
>
> $$\sin\omega\sum_{n=0}^{M-1} c'(n)\cos(\omega n) = c'(0)\sin\omega + \frac{1}{2}\sum_{n=1}^{M-1} c'(n)\left\{\sin\left[\omega(n + 1)\right] - \sin\left[\omega(n - 1)\right]\right\}$$
>
> Lưu ý khi $n = 1$: $\sin[\omega(1 - 1)] = \sin 0 = 0$. Đổi biến để quy về $\sin(\omega i)$ ($i = n + 1$ ở tổng cộng $\implies i = 2 \dots M$; $i = n - 1$ ở tổng trừ $\implies i = 1 \dots M - 2$):
>
> $$= c'(0)\sin\omega + \frac{1}{2}\sum_{i=2}^{M} c'(i - 1)\sin(\omega i) - \frac{1}{2}\sum_{i=1}^{M-2} c'(i + 1)\sin(\omega i)$$
>
> Đồng nhất hệ số của $\sin(\omega i)$ với vế trái $\sum_{i=1}^{M} c(i)\sin(\omega i)$:
>
> - $i = 1$: $c(1) = c'(0) - \dfrac{1}{2}c'(2)$
> - $2 \le i \le M - 2$: $c(i) = \dfrac{1}{2}\left[c'(i - 1) - c'(i + 1)\right]$
> - $i = M - 1 = \dfrac{N - 1}{2} - 1$: $c(M - 1) = \dfrac{1}{2}c'(M - 2)$
> - $i = M = \dfrac{N - 1}{2}$: $c(M) = \dfrac{1}{2}c'(M - 1)$

#### Đề bài

**Bài tập 5-46.** Hãy chứng minh quan hệ giữa các hệ số $d'(n)$ và $d(n)$ trong biểu thức (5.9.1.5) (FIR loại 4, $N$ chẵn, phản đối xứng):

- $d(1) = d'(0) - \dfrac{1}{2}d'(1)$
- $d(i) = \dfrac{1}{2}\left[d'(i - 1) - d'(i)\right]$ với $i = 2, 3, \dots, \left(\dfrac{N}{2} - 1\right)$
- $d\left(\dfrac{N}{2}\right) = \dfrac{1}{2}d'\left(\dfrac{N}{2} - 1\right)$

> **Question #1: Chứng minh quan hệ $d(i)$ theo $d'(n)$ cho FIR loại 4**
>
> Xuất phát từ $\sum_{n=1}^{N/2} d(n)\sin\left[\omega(n - \frac{1}{2})\right] = \sin\left(\frac{\omega}{2}\right)\sum_{n=0}^{\frac{N}{2}-1} d'(n)\cos(\omega n)$, chứng minh các công thức (5.9.1.5).

> **Answer #1: Chứng minh quan hệ $d(i)$ theo $d'(n)$ cho FIR loại 4**
>
> Đặt $K = \dfrac{N}{2}$. Khai triển vế phải bằng $\sin\left(\frac{\omega}{2}\right)\cos(\omega n) = \frac{1}{2}\left\{\sin\left[\omega\left(n + \frac{1}{2}\right)\right] - \sin\left[\omega\left(n - \frac{1}{2}\right)\right]\right\}$:
>
> $$\sin\left(\frac{\omega}{2}\right)\sum_{n=0}^{K-1} d'(n)\cos(\omega n) = d'(0)\sin\left(\frac{\omega}{2}\right) + \frac{1}{2}\sum_{n=1}^{K-1} d'(n)\left\{\sin\left[\omega\left(n + \frac{1}{2}\right)\right] - \sin\left[\omega\left(n - \frac{1}{2}\right)\right]\right\}$$
>
> Đổi biến để quy về $\sin\left[\omega\left(i - \frac{1}{2}\right)\right]$ ($i = n + 1$ ở tổng cộng $\implies i = 2 \dots K$; $i = n$ ở tổng trừ $\implies i = 1 \dots K - 1$):
>
> $$= d'(0)\sin\left(\frac{\omega}{2}\right) + \frac{1}{2}\sum_{i=2}^{K} d'(i - 1)\sin\left[\omega\left(i - \frac{1}{2}\right)\right] - \frac{1}{2}\sum_{i=1}^{K-1} d'(i)\sin\left[\omega\left(i - \frac{1}{2}\right)\right]$$
>
> Đồng nhất hệ số với vế trái $\sum_{i=1}^{K} d(i)\sin\left[\omega\left(i - \frac{1}{2}\right)\right]$:
>
> - $i = 1$: $d(1) = d'(0) - \dfrac{1}{2}d'(1)$
> - $2 \le i \le K - 1$: $d(i) = \dfrac{1}{2}\left[d'(i - 1) - d'(i)\right]$
> - $i = K = \dfrac{N}{2}$: $d\left(\dfrac{N}{2}\right) = \dfrac{1}{2}d'\left(\dfrac{N}{2} - 1\right)$

#### Đề bài

**Bài tập 5-47.** Hãy xác định hàm trọng số $W(e^{j\omega})$ đối với các bộ lọc số FIR thông thấp, thông cao, thông dải và chắn dải nếu ta có:

- $|E(e^{j\omega})| = \delta_1$ ở dải thông
- $|E(e^{j\omega})| = \delta_2$ ở dải chắn
- $\delta_1 > \delta_2$

> **Question #1: Xác định hàm trọng số $W(e^{j\omega})$ cho 4 loại bộ lọc FIR theo Chebyshev**
>
> Tìm biểu thức hàm trọng số $W(e^{j\omega})$ (chuẩn hóa trọng số nhỏ hơn bằng $1$) và ghi rõ miền dải thông/dải chắn cho bộ lọc thông thấp, thông cao, thông dải và chắn dải khi $\delta_1 > \delta_2$.

> **Answer #1: Xác định hàm trọng số $W(e^{j\omega})$ cho 4 loại bộ lọc FIR theo Chebyshev**
>
> Trong bài toán gần đúng Chebyshev (thuật toán Remez), sai số có trọng số $E_w(e^{j\omega}) = W(e^{j\omega})\,[A(e^{j\omega}) - A_d(e^{j\omega})]$ được cực tiểu hóa sao cho độ gợn có trọng số cực đại bằng nhau trên mọi dải:
>
> $$W_p\,\delta_1 = W_s\,\delta_2 = \delta \implies \frac{W_s}{W_p} = \frac{\delta_1}{\delta_2}$$
>
> Vì $\delta_1 > \delta_2$, theo quy ước chuẩn hóa trọng số nhỏ hơn bằng $1$ (như Ví dụ 5.9.3.2 trang 369), chọn $W_p = 1 \implies W_s = \dfrac{\delta_1}{\delta_2}$:
>
> $$W(e^{j\omega}) = \begin{cases} 1 & \omega \in \text{dải thông} \\ \dfrac{\delta_1}{\delta_2} & \omega \in \text{dải chắn} \end{cases}$$
>
> Miền tần số cụ thể của từng loại bộ lọc trên $[0, \pi]$:
>
> | Loại bộ lọc | Dải thông ($W = 1$) | Dải chắn ($W = \delta_1/\delta_2$) |
> |---|---|---|
> | Thông thấp (LPF) | $[0,\; \omega_p]$ | $[\omega_s,\; \pi]$ |
> | Thông cao (HPF) | $[\omega_p,\; \pi]$ | $[0,\; \omega_s]$ |
> | Thông dải (BPF) | $[\omega_{p1},\; \omega_{p2}]$ | $[0,\; \omega_{s1}] \cup [\omega_{s2},\; \pi]$ |
> | Chắn dải (BSF) | $[0,\; \omega_{p1}] \cup [\omega_{p2},\; \pi]$ | $[\omega_{s1},\; \omega_{s2}]$ |
