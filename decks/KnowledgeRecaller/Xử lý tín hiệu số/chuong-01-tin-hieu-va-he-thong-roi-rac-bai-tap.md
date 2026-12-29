# Xử lý tín hiệu số

## Chương 1: Tín hiệu và hệ thống rời rạc

### Dạng 1: Các dãy rời rạc cơ bản và quan hệ giữa các dãy

#### Đề bài

**Bài tập 1-1.** Hãy tìm quan hệ giữa dãy xung đơn vị $\delta(n)$ và dãy nhảy đơn vị $u(n)$.

> **Question #1: Biểu diễn dãy xung đơn vị theo dãy nhảy đơn vị**
>
> Viết công thức biểu diễn dãy xung đơn vị $\delta(n)$ theo dãy nhảy đơn vị $u(n)$ và kiểm chứng cho từng miền giá trị của $n$.

> **Answer #1: Biểu diễn dãy xung đơn vị theo dãy nhảy đơn vị**
>
> Ta có định nghĩa:
>
> $$\delta(n) = \begin{cases} 1 & n = 0 \\ 0 & n \ne 0 \end{cases}, \qquad u(n) = \begin{cases} 1 & n \ge 0 \\ 0 & n < 0 \end{cases}$$
>
> Suy ra sai phân bậc nhất của $u(n)$ là:
>
> $$u(n) - u(n-1) = \begin{cases} 1 - 1 = 0 & n \ge 1 \\ 1 - 0 = 1 & n = 0 \\ 0 - 0 = 0 & n \le -1 \end{cases}$$
>
> Vậy quan hệ là:
>
> $$\delta(n) = u(n) - u(n-1)$$

> **Question #2: Biểu diễn dãy nhảy đơn vị theo dãy xung đơn vị**
>
> Viết công thức biểu diễn dãy nhảy đơn vị $u(n)$ theo dãy xung đơn vị $\delta(n)$ (hai dạng tổng tương đương).

> **Answer #2: Biểu diễn dãy nhảy đơn vị theo dãy xung đơn vị**
>
> Dãy nhảy đơn vị bằng tổng tích lũy của dãy xung đơn vị từ $-\infty$ đến $n$:
>
> $$u(n) = \sum_{k=-\infty}^{n} \delta(k)$$
>
> Đặt $m = n - k$ (khi $k$ chạy từ $-\infty$ đến $n$ thì $m$ chạy từ $+\infty$ về $0$), ta được dạng tương đương:
>
> $$u(n) = \sum_{m=0}^{\infty} \delta(n-m) = \delta(n) + \delta(n-1) + \delta(n-2) + \dots$$
>
> Kiểm chứng: với $n \ge 0$, trong tổng chỉ có duy nhất một số hạng $m = n$ (hay $k = 0$) bằng $1$, còn lại bằng $0$, nên $u(n) = 1$. Với $n < 0$, mọi số hạng đều bằng $0$, nên $u(n) = 0$.

#### Đề bài

**Bài tập 1-2.** Hãy tìm biểu diễn toán học và đồ thị của các dãy sau đây với $N > n_0$:

- $\text{rect}_{N-n_0}(n)$
- $\text{rect}_{N-n_0}(n-n_0)$

> **Question #1: Biểu diễn toán học và đồ thị của $\text{rect}_{N-n_0}(n)$**
>
> Viết biểu thức toán học từng đoạn và vẽ đồ thị dãy chữ nhật $\text{rect}_{N-n_0}(n)$ với $N > n_0$.

> **Answer #1: Biểu diễn toán học và đồ thị của $\text{rect}_{N-n_0}(n)$**
>
> Theo định nghĩa dãy chữ nhật chiều dài $M$: $\text{rect}_M(n) = 1$ với $0 \le n \le M - 1$ và bằng $0$ với $n$ còn lại. Thay $M = N - n_0$ (vì $N > n_0$ nên $M \ge 1$):
>
> $$\text{rect}_{N-n_0}(n) = \begin{cases} 1 & 0 \le n \le N - n_0 - 1 \\ 0 & n \text{ còn lại} \end{cases}$$
>
> Dãy có chiều dài $L = N - n_0$ mẫu, bắt đầu tại $n = 0$ và kết thúc tại $n = N - n_0 - 1$.
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 420 155" width="420" height="155">
>   <g stroke="currentColor" fill="none" stroke-width="1.5">
>     <line x1="30" y1="115" x2="395" y2="115"/>
>     <polygon points="395,115 387,111 387,119" fill="currentColor" stroke="none"/>
>     <line x1="120" y1="130" x2="120" y2="20"/>
>     <polygon points="120,20 116,28 124,28" fill="currentColor" stroke="none"/>
>     <line x1="120" y1="55" x2="295" y2="55" stroke-dasharray="5,4" stroke-width="1"/>
>     <line x1="120" y1="115" x2="120" y2="55"/>
>     <line x1="155" y1="115" x2="155" y2="55"/>
>     <line x1="190" y1="115" x2="190" y2="55"/>
>     <line x1="295" y1="115" x2="295" y2="55"/>
>   </g>
>   <g fill="currentColor" stroke="none">
>     <circle cx="50" cy="115" r="2.5"/>
>     <circle cx="85" cy="115" r="2.5"/>
>     <circle cx="120" cy="55" r="3"/>
>     <circle cx="155" cy="55" r="3"/>
>     <circle cx="190" cy="55" r="3"/>
>     <circle cx="295" cy="55" r="3"/>
>     <circle cx="330" cy="115" r="2.5"/>
>     <circle cx="365" cy="115" r="2.5"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="12">
>     <text x="130" y="26">rect</text>
>     <text x="152" y="30" font-size="9">N-n₀</text>
>     <text x="172" y="26">(n)</text>
>     <text x="106" y="59">1</text>
>     <text x="392" y="133">n</text>
>     <text x="41" y="133">-2</text>
>     <text x="76" y="133">-1</text>
>     <text x="116" y="133">0</text>
>     <text x="151" y="133">1</text>
>     <text x="186" y="133">2</text>
>     <text x="233" y="85">. . .</text>
>     <text x="267" y="133">N-n₀-1</text>
>   </g>
> </svg>

> **Question #2: Biểu diễn toán học và đồ thị của $\text{rect}_{N-n_0}(n-n_0)$**
>
> Viết biểu thức toán học từng đoạn và vẽ đồ thị dãy $\text{rect}_{N-n_0}(n-n_0)$ với $N > n_0$ (minh họa trường hợp $n_0 > 0$).

> **Answer #2: Biểu diễn toán học và đồ thị của $\text{rect}_{N-n_0}(n-n_0)$**
>
> Thay biến $n$ bằng $n - n_0$ trong biểu thức của $\text{rect}_{N-n_0}(n)$, ta có điều kiện:
>
> $$0 \le n - n_0 \le N - n_0 - 1 \iff n_0 \le n \le N - 1$$
>
> Vậy:
>
> $$\text{rect}_{N-n_0}(n-n_0) = \begin{cases} 1 & n_0 \le n \le N - 1 \\ 0 & n \text{ còn lại} \end{cases}$$
>
> Đây là dãy $\text{rect}_{N-n_0}(n)$ được dịch sang phải $n_0$ mẫu (nếu $n_0 > 0$), vẫn có chiều dài $L = N - n_0$ mẫu (từ $n_0$ đến $N - 1$).
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 420 155" width="420" height="155">
>   <g stroke="currentColor" fill="none" stroke-width="1.5">
>     <line x1="30" y1="115" x2="395" y2="115"/>
>     <polygon points="395,115 387,111 387,119" fill="currentColor" stroke="none"/>
>     <line x1="85" y1="130" x2="85" y2="20"/>
>     <polygon points="85,20 81,28 89,28" fill="currentColor" stroke="none"/>
>     <line x1="85" y1="55" x2="325" y2="55" stroke-dasharray="5,4" stroke-width="1"/>
>     <line x1="185" y1="115" x2="185" y2="55"/>
>     <line x1="220" y1="115" x2="220" y2="55"/>
>     <line x1="325" y1="115" x2="325" y2="55"/>
>   </g>
>   <g fill="currentColor" stroke="none">
>     <circle cx="50" cy="115" r="2.5"/>
>     <circle cx="85" cy="115" r="2.5"/>
>     <circle cx="120" cy="115" r="2.5"/>
>     <circle cx="185" cy="55" r="3"/>
>     <circle cx="220" cy="55" r="3"/>
>     <circle cx="325" cy="55" r="3"/>
>     <circle cx="360" cy="115" r="2.5"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="12">
>     <text x="95" y="26">rect</text>
>     <text x="117" y="30" font-size="9">N-n₀</text>
>     <text x="137" y="26">(n-n₀)</text>
>     <text x="71" y="59">1</text>
>     <text x="392" y="133">n</text>
>     <text x="81" y="133">0</text>
>     <text x="116" y="133">1</text>
>     <text x="145" y="133">...</text>
>     <text x="178" y="133">n₀</text>
>     <text x="208" y="133">n₀+1</text>
>     <text x="263" y="85">. . .</text>
>     <text x="313" y="133">N-1</text>
>     <text x="355" y="133">N</text>
>   </g>
> </svg>

#### Đề bài

**Bài tập 1-3.** Hãy tìm quan hệ giữa dãy nhảy đơn vị $u(n)$ và dãy chữ nhật $\text{rect}_N(n)$.

> **Question #1: Biểu diễn dãy chữ nhật theo dãy nhảy đơn vị**
>
> Viết công thức biểu diễn $\text{rect}_N(n)$ và dạng dịch tổng quát $\text{rect}_N(n-n_0)$ theo $u(n)$.

> **Answer #1: Biểu diễn dãy chữ nhật theo dãy nhảy đơn vị**
>
> Ta xét hiệu $u(n) - u(n-N)$:
>
> $$u(n) - u(n-N) = \begin{cases} 0 - 0 = 0 & n < 0 \\ 1 - 0 = 1 & 0 \le n \le N - 1 \\ 1 - 1 = 0 & n \ge N \end{cases}$$
>
> Kết quả trùng khớp với định nghĩa $\text{rect}_N(n)$, do đó:
>
> $$\text{rect}_N(n) = u(n) - u(n-N)$$
>
> Tổng quát khi dịch đi $n_0$ mẫu:
>
> $$\text{rect}_N(n-n_0) = u(n-n_0) - u(n-n_0-N)$$

> **Question #2: Biểu diễn dãy nhảy đơn vị theo dãy chữ nhật**
>
> Viết công thức biểu diễn dãy nhảy đơn vị $u(n)$ theo dãy chữ nhật $\text{rect}_N(n)$ (bằng giới hạn và bằng chuỗi).

> **Answer #2: Biểu diễn dãy nhảy đơn vị theo dãy chữ nhật**
>
> Khi chiều dài $N \to \infty$, dãy chữ nhật $\text{rect}_N(n)$ nhận giá trị $1$ với mọi $n \ge 0$ và $0$ với $n < 0$:
>
> $$u(n) = \lim_{N \to \infty} \text{rect}_N(n)$$
>
> Hoặc với $N \ge 1$ cố định, có thể ghép nối tiếp các dãy chữ nhật không chồng lấn:
>
> $$u(n) = \sum_{k=0}^{\infty} \text{rect}_N(n - kN)$$

#### Đề bài

**Bài tập 1-4.** Hãy tìm quan hệ giữa dãy nhảy đơn vị $u(n)$ và dãy dốc đơn vị $r(n)$.

> **Question #1: Biểu diễn dãy dốc đơn vị theo dãy nhảy đơn vị**
>
> Viết các công thức biểu diễn dãy dốc đơn vị $r(n)$ theo dãy nhảy đơn vị $u(n)$ (dạng tích, dạng tổng tích lũy và dạng tích chập).

> **Answer #1: Biểu diễn dãy dốc đơn vị theo dãy nhảy đơn vị**
>
> Theo định nghĩa:
>
> $$r(n) = \begin{cases} n & n \ge 0 \\ 0 & n < 0 \end{cases}$$
>
> Dạng tích trực tiếp:
>
> $$r(n) = n\,u(n)$$
>
> Dạng tổng tích lũy: vì với $n \ge 1$ có $n$ số hạng $1$ từ $k = 1$ đến $n$ (và với $n \le 0$ tổng bằng $0$):
>
> $$r(n) = \sum_{k=-\infty}^{n} u(k-1) = \sum_{m=1}^{\infty} u(n-m)$$
>
> Dạng tích chập:
>
> $$r(n) = u(n) * u(n-1)$$

> **Question #2: Biểu diễn dãy nhảy đơn vị theo dãy dốc đơn vị**
>
> Viết công thức biểu diễn dãy nhảy đơn vị $u(n)$ theo dãy dốc đơn vị $r(n)$ và kiểm chứng cho từng miền giá trị của $n$.

> **Answer #2: Biểu diễn dãy nhảy đơn vị theo dãy dốc đơn vị**
>
> Xét hiệu $r(n+1) - r(n)$:
>
> $$r(n+1) - r(n) = \begin{cases} (n+1) - n = 1 & n \ge 0 \\ 0 - 0 = 0 & n < 0 \end{cases}$$
>
> Suy ra:
>
> $$u(n) = r(n+1) - r(n)$$
>
> Tương đương, dịch phải $1$ mẫu ta cũng có:
>
> $$u(n-1) = r(n) - r(n-1)$$


### Dạng 2: Tính tuyến tính và tính bất biến của hệ thống

#### Đề bài

**Bài tập 1-5.** Hãy xét các hệ thống sau đây có phải là tuyến tính hay không?

- a) $T[x(n)] = x^2(n) = y(n)$
- b) $T[x(n)] = n\,x(n) = y(n)$

> **Question #1: Xét tính tuyến tính của hệ $T[x(n)] = x^2(n)$**
>
> Hệ thống $y(n) = T[x(n)] = x^2(n)$ có phải là hệ thống tuyến tính không? Chứng minh.

> **Answer #1: Xét tính tuyến tính của hệ $T[x(n)] = x^2(n)$**
>
> Một hệ thống là tuyến tính khi và chỉ khi thỏa mãn nguyên lý chồng chất với mọi tín hiệu $x_1(n), x_2(n)$ và hằng số $a_1, a_2$:
>
> $$T[a_1 x_1(n) + a_2 x_2(n)] = a_1 T[x_1(n)] + a_2 T[x_2(n)]$$
>
> Ta tính hai vế:
>
> - Vế trái: $T[a_1 x_1(n) + a_2 x_2(n)] = [a_1 x_1(n) + a_2 x_2(n)]^2 = a_1^2 x_1^2(n) + 2 a_1 a_2 x_1(n) x_2(n) + a_2^2 x_2^2(n)$.
> - Vế phải: $a_1 T[x_1(n)] + a_2 T[x_2(n)] = a_1 x_1^2(n) + a_2 x_2^2(n)$.
>
> Hai vế không bằng nhau trong trường hợp tổng quát (ví dụ chọn $a_1 = a_2 = 1$ và $x_1(n) = x_2(n) = \delta(n)$ cho vế trái bằng $4\delta(n)$ còn vế phải bằng $2\delta(n)$).
>
> **Kết luận:** Hệ thống **không tuyến tính**.

> **Question #2: Xét tính tuyến tính của hệ $T[x(n)] = n\,x(n)$**
>
> Hệ thống $y(n) = T[x(n)] = n\,x(n)$ có phải là hệ thống tuyến tính không? Chứng minh.

> **Answer #2: Xét tính tuyến tính của hệ $T[x(n)] = n\,x(n)$**
>
> Kiểm tra nguyên lý chồng chất với mọi $x_1(n), x_2(n)$ và hằng số $a_1, a_2$:
>
> - Vế trái:
>
> $$T[a_1 x_1(n) + a_2 x_2(n)] = n[a_1 x_1(n) + a_2 x_2(n)] = a_1 n\,x_1(n) + a_2 n\,x_2(n)$$
>
> - Vế phải:
>
> $$a_1 T[x_1(n)] + a_2 T[x_2(n)] = a_1 n\,x_1(n) + a_2 n\,x_2(n)$$
>
> Hai vế hoàn toàn bằng nhau với mọi $n$.
>
> **Kết luận:** Hệ thống là **tuyến tính**.

#### Đề bài

**Bài tập 1-6.** Hãy xét các hệ thống sau đây có phải là bất biến theo biến $n$ hay không?

- a) $y(n) = x^2(n)$
- b) $y(n) = n\,x(n)$

> **Question #1: Xét tính bất biến của hệ $y(n) = x^2(n)$**
>
> Hệ thống $y(n) = T[x(n)] = x^2(n)$ có phải là hệ thống bất biến theo biến $n$ không? Chứng minh.

> **Answer #1: Xét tính bất biến của hệ $y(n) = x^2(n)$**
>
> Một hệ thống là bất biến theo $n$ khi và chỉ khi với mọi $n_0$ nguyên:
>
> $$T[x(n - n_0)] = y(n - n_0)$$
>
> Ta tính hai vế:
>
> - Đáp ứng với tín hiệu vào bị dịch $x_1(n) = x(n - n_0)$:
>
> $$y_1(n) = T[x(n - n_0)] = x_1^2(n) = x^2(n - n_0)$$
>
> - Đáp ứng $y(n)$ dịch đi $n_0$ mẫu:
>
> $$y(n - n_0) = x^2(n - n_0)$$
>
> Ta thấy $y_1(n) = y(n - n_0)$ với mọi $n$ và mọi $n_0$.
>
> **Kết luận:** Hệ thống là **bất biến** theo biến $n$.

> **Question #2: Xét tính bất biến của hệ $y(n) = n\,x(n)$**
>
> Hệ thống $y(n) = T[x(n)] = n\,x(n)$ có phải là hệ thống bất biến theo biến $n$ không? Chứng minh.

> **Answer #2: Xét tính bất biến của hệ $y(n) = n\,x(n)$**
>
> Kiểm tra điều kiện bất biến với một lượng dịch nguyên $n_0 \ne 0$:
>
> - Đáp ứng với tín hiệu vào bị dịch $x_1(n) = x(n - n_0)$:
>
> $$y_1(n) = T[x(n - n_0)] = n\,x_1(n) = n\,x(n - n_0)$$
>
> - Đáp ứng $y(n)$ dịch đi $n_0$ mẫu:
>
> $$y(n - n_0) = (n - n_0)\,x(n - n_0)$$
>
> Do $n \ne n - n_0$ khi $n_0 \ne 0$, nên $y_1(n) \ne y(n - n_0)$ (ví dụ với $x(n) = \delta(n)$ và $n_0 = 1$: $y(n) = 0$ nên $y(n-1) = 0$, nhưng $y_1(n) = n\,\delta(n-1) = \delta(n-1) \ne 0$).
>
> **Kết luận:** Hệ thống **không bất biến** theo biến $n$ (hệ biến thiên theo $n$).


### Dạng 3: Tích chập, đáp ứng xung, tính nhân quả và tính ổn định

#### Đề bài

**Bài tập 1-7.** Hãy tính các tích chập $x(n) * h(n) = y(n)$ cho bốn cặp tín hiệu được biểu diễn bằng đồ thị trên Hình BT 1.7a, b, c, d.

> **Question #1: Tích chập câu a (Hình BT 1.7a)**
>
> Tính $y(n) = x(n) * h(n)$ với hai dãy $x(n)$ và $h(n)$ dưới đây:
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 440 120" width="440" height="120">
>   <g stroke="currentColor" fill="none" stroke-width="1.4">
>     <line x1="20" y1="88" x2="195" y2="88"/>
>     <polygon points="195,88 188,84 188,92" fill="currentColor" stroke="none"/>
>     <line x1="95" y1="102" x2="95" y2="18"/>
>     <polygon points="95,18 91,25 99,25" fill="currentColor" stroke="none"/>
>     <line x1="95" y1="88" x2="95" y2="54"/>
>     <line x1="240" y1="88" x2="415" y2="88"/>
>     <polygon points="415,88 408,84 408,92" fill="currentColor" stroke="none"/>
>     <line x1="315" y1="102" x2="315" y2="18"/>
>     <polygon points="315,18 311,25 319,25" fill="currentColor" stroke="none"/>
>     <line x1="315" y1="88" x2="315" y2="34"/>
>     <line x1="345" y1="88" x2="345" y2="61"/>
>   </g>
>   <g fill="currentColor" stroke="none">
>     <circle cx="65" cy="88" r="2.2"/>
>     <circle cx="95" cy="54" r="3"/>
>     <circle cx="125" cy="88" r="2.2"/>
>     <circle cx="155" cy="88" r="2.2"/>
>     <circle cx="285" cy="88" r="2.2"/>
>     <circle cx="315" cy="34" r="3"/>
>     <circle cx="345" cy="61" r="3"/>
>     <circle cx="375" cy="88" r="2.2"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="11">
>     <text x="103" y="25">x(n) = δ(n)</text>
>     <text x="82" y="57">1</text>
>     <text x="58" y="103">-1</text>
>     <text x="92" y="103">0</text>
>     <text x="122" y="103">1</text>
>     <text x="192" y="103">n</text>
>     <text x="323" y="25">h(n)</text>
>     <text x="302" y="38">2</text>
>     <text x="302" y="65">1</text>
>     <text x="278" y="103">-1</text>
>     <text x="312" y="103">0</text>
>     <text x="342" y="103">1</text>
>     <text x="412" y="103">n</text>
>   </g>
> </svg>

> **Answer #1: Tích chập câu a (Hình BT 1.7a)**
>
> Từ đồ thị ta có:
>
> $$x(n) = \delta(n), \qquad h(n) = 2\delta(n) + \delta(n-1)$$
>
> Áp dụng tính chất phần tử đơn vị của phép tích chập $h(n) * \delta(n) = h(n)$:
>
> $$y(n) = \delta(n) * h(n) = h(n) = 2\delta(n) + \delta(n-1)$$
>
> Dạng dãy số:
>
> $$y(n) = \{2, 1\} \text{ tại } n = 0, 1 \quad (y(n) = 0 \text{ với } n \text{ còn lại})$$

> **Question #2: Tích chập câu b (Hình BT 1.7b)**
>
> Tính $y(n) = x(n) * h(n)$ với hai dãy $x(n)$ và $h(n)$ dưới đây:
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 440 120" width="440" height="120">
>   <g stroke="currentColor" fill="none" stroke-width="1.4">
>     <line x1="20" y1="88" x2="195" y2="88"/>
>     <polygon points="195,88 188,84 188,92" fill="currentColor" stroke="none"/>
>     <line x1="95" y1="102" x2="95" y2="18"/>
>     <polygon points="95,18 91,25 99,25" fill="currentColor" stroke="none"/>
>     <line x1="95" y1="54" x2="125" y2="54" stroke-dasharray="4,3" stroke-width="1"/>
>     <line x1="125" y1="88" x2="125" y2="54"/>
>     <line x1="240" y1="88" x2="415" y2="88"/>
>     <polygon points="415,88 408,84 408,92" fill="currentColor" stroke="none"/>
>     <line x1="315" y1="102" x2="315" y2="18"/>
>     <polygon points="315,18 311,25 319,25" fill="currentColor" stroke="none"/>
>     <line x1="315" y1="88" x2="315" y2="34"/>
>     <line x1="345" y1="88" x2="345" y2="61"/>
>   </g>
>   <g fill="currentColor" stroke="none">
>     <circle cx="65" cy="88" r="2.2"/>
>     <circle cx="95" cy="88" r="2.2"/>
>     <circle cx="125" cy="54" r="3"/>
>     <circle cx="155" cy="88" r="2.2"/>
>     <circle cx="285" cy="88" r="2.2"/>
>     <circle cx="315" cy="34" r="3"/>
>     <circle cx="345" cy="61" r="3"/>
>     <circle cx="375" cy="88" r="2.2"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="11">
>     <text x="103" y="25">x(n) = δ(n-1)</text>
>     <text x="82" y="58">1</text>
>     <text x="58" y="103">-1</text>
>     <text x="92" y="103">0</text>
>     <text x="122" y="103">1</text>
>     <text x="192" y="103">n</text>
>     <text x="323" y="25">h(n)</text>
>     <text x="302" y="38">2</text>
>     <text x="302" y="65">1</text>
>     <text x="278" y="103">-1</text>
>     <text x="312" y="103">0</text>
>     <text x="342" y="103">1</text>
>     <text x="412" y="103">n</text>
>   </g>
> </svg>

> **Answer #2: Tích chập câu b (Hình BT 1.7b)**
>
> Từ đồ thị ta có:
>
> $$x(n) = \delta(n-1), \qquad h(n) = 2\delta(n) + \delta(n-1)$$
>
> Áp dụng tính chất dịch của tích chập với xung trễ $h(n) * \delta(n - n_0) = h(n - n_0)$:
>
> $$y(n) = \delta(n-1) * h(n) = h(n-1) = 2\delta(n-1) + \delta(n-2)$$
>
> Dạng dãy số:
>
> $$y(n) = \{2, 1\} \text{ tại } n = 1, 2 \quad (y(n) = 0 \text{ với } n \text{ còn lại})$$

> **Question #3: Tích chập câu c (Hình BT 1.7c)**
>
> Tính $y(n) = x(n) * h(n)$ với hai dãy $x(n)$ và $h(n)$ dưới đây:
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 440 135" width="440" height="135">
>   <g stroke="currentColor" fill="none" stroke-width="1.4">
>     <line x1="20" y1="78" x2="195" y2="78"/>
>     <polygon points="195,78 188,74 188,82" fill="currentColor" stroke="none"/>
>     <line x1="85" y1="122" x2="85" y2="15"/>
>     <polygon points="85,15 81,22 89,22" fill="currentColor" stroke="none"/>
>     <line x1="85" y1="78" x2="85" y2="28"/>
>     <line x1="115" y1="78" x2="115" y2="103"/>
>     <line x1="85" y1="103" x2="115" y2="103" stroke-dasharray="4,3" stroke-width="1"/>
>     <line x1="240" y1="78" x2="415" y2="78"/>
>     <polygon points="415,78 408,74 408,82" fill="currentColor" stroke="none"/>
>     <line x1="305" y1="122" x2="305" y2="15"/>
>     <polygon points="305,15 301,22 309,22" fill="currentColor" stroke="none"/>
>     <line x1="305" y1="78" x2="305" y2="103"/>
>     <line x1="335" y1="78" x2="335" y2="28"/>
>     <line x1="365" y1="78" x2="365" y2="53"/>
>     <line x1="305" y1="28" x2="335" y2="28" stroke-dasharray="4,3" stroke-width="1"/>
>     <line x1="305" y1="53" x2="365" y2="53" stroke-dasharray="4,3" stroke-width="1"/>
>   </g>
>   <g fill="currentColor" stroke="none">
>     <circle cx="55" cy="78" r="2.2"/>
>     <circle cx="85" cy="28" r="3"/>
>     <circle cx="115" cy="103" r="3"/>
>     <circle cx="145" cy="78" r="2.2"/>
>     <circle cx="275" cy="78" r="2.2"/>
>     <circle cx="305" cy="103" r="3"/>
>     <circle cx="335" cy="28" r="3"/>
>     <circle cx="365" cy="53" r="3"/>
>     <circle cx="395" cy="78" r="2.2"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="11">
>     <text x="93" y="23">x(n)</text>
>     <text x="72" y="32">2</text>
>     <text x="67" y="107">-1</text>
>     <text x="48" y="93">-1</text>
>     <text x="74" y="93">0</text>
>     <text x="112" y="72">1</text>
>     <text x="142" y="93">2</text>
>     <text x="192" y="93">n</text>
>     <text x="313" y="23">h(n)</text>
>     <text x="292" y="32">2</text>
>     <text x="292" y="57">1</text>
>     <text x="287" y="107">-1</text>
>     <text x="268" y="93">-1</text>
>     <text x="294" y="93">0</text>
>     <text x="332" y="93">1</text>
>     <text x="362" y="93">2</text>
>     <text x="412" y="93">n</text>
>   </g>
> </svg>

> **Answer #3: Tích chập câu c (Hình BT 1.7c)**
>
> Từ đồ thị ta đọc được hai dãy:
>
> $$x(n) = 2\delta(n) - \delta(n-1), \qquad h(n) = -\delta(n) + 2\delta(n-1) + \delta(n-2)$$
>
> Dùng tính tuyến tính và tính dịch của phép tích chập:
>
> $$y(n) = 2h(n) - h(n-1)$$
>
> Lập bảng từng giá trị:
>
> | $n$ | $0$ | $1$ | $2$ | $3$ |
> |---|---|---|---|---|
> | $2h(n)$ | $-2$ | $4$ | $2$ | $0$ |
> | $-h(n-1)$ | $0$ | $1$ | $-2$ | $-1$ |
> | $y(n)$ | $-2$ | $5$ | $0$ | $-1$ |
>
> Vậy:
>
> $$y(n) = -2\delta(n) + 5\delta(n-1) - \delta(n-3)$$
>
> Tức là $y(n) = \{-2, 5, 0, -1\}$ tại $n = 0, 1, 2, 3$ và bằng $0$ với các $n$ còn lại.

> **Question #4: Tích chập câu d (Hình BT 1.7d)**
>
> Tính $y(n) = x(n) * h(n)$ với hai dãy $x(n)$ và $h(n)$ dưới đây:
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 440 125" width="440" height="125">
>   <g stroke="currentColor" fill="none" stroke-width="1.4">
>     <line x1="15" y1="90" x2="195" y2="90"/>
>     <polygon points="195,90 188,86 188,94" fill="currentColor" stroke="none"/>
>     <line x1="130" y1="104" x2="130" y2="18"/>
>     <polygon points="130,18 126,25 134,25" fill="currentColor" stroke="none"/>
>     <line x1="40" y1="56" x2="130" y2="56" stroke-dasharray="4,3" stroke-width="1"/>
>     <line x1="40" y1="90" x2="40" y2="56"/>
>     <line x1="70" y1="90" x2="70" y2="56"/>
>     <line x1="100" y1="90" x2="100" y2="56"/>
>     <line x1="130" y1="90" x2="130" y2="56"/>
>     <line x1="235" y1="90" x2="420" y2="90"/>
>     <polygon points="420,90 413,86 413,94" fill="currentColor" stroke="none"/>
>     <line x1="310" y1="104" x2="310" y2="18"/>
>     <polygon points="310,18 306,25 314,25" fill="currentColor" stroke="none"/>
>     <line x1="280" y1="90" x2="280" y2="62"/>
>     <line x1="310" y1="90" x2="310" y2="34"/>
>     <line x1="340" y1="90" x2="340" y2="34"/>
>     <line x1="370" y1="90" x2="370" y2="62"/>
>     <line x1="280" y1="62" x2="370" y2="62" stroke-dasharray="4,3" stroke-width="1"/>
>     <line x1="310" y1="34" x2="340" y2="34" stroke-dasharray="4,3" stroke-width="1"/>
>   </g>
>   <g fill="currentColor" stroke="none">
>     <circle cx="40" cy="56" r="3"/>
>     <circle cx="70" cy="56" r="3"/>
>     <circle cx="100" cy="56" r="3"/>
>     <circle cx="130" cy="56" r="3"/>
>     <circle cx="160" cy="90" r="2.2"/>
>     <circle cx="250" cy="90" r="2.2"/>
>     <circle cx="280" cy="62" r="3"/>
>     <circle cx="310" cy="34" r="3"/>
>     <circle cx="340" cy="34" r="3"/>
>     <circle cx="370" cy="62" r="3"/>
>     <circle cx="400" cy="90" r="2.2"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="11">
>     <text x="138" y="25">x(n)</text>
>     <text x="18" y="60">...</text>
>     <text x="135" y="54">1</text>
>     <text x="93" y="105">-1</text>
>     <text x="127" y="105">0</text>
>     <text x="157" y="105">1</text>
>     <text x="192" y="105">n</text>
>     <text x="318" y="25">h(n)</text>
>     <text x="296" y="38">2</text>
>     <text x="296" y="60">1</text>
>     <text x="273" y="105">-1</text>
>     <text x="307" y="105">0</text>
>     <text x="337" y="105">1</text>
>     <text x="367" y="105">2</text>
>     <text x="417" y="105">n</text>
>   </g>
> </svg>

> **Answer #4: Tích chập câu d (Hình BT 1.7d)**
>
> Từ đồ thị ta có:
>
> $$x(n) = u(-n) = \begin{cases} 1 & n \le 0 \\ 0 & n > 0 \end{cases}, \qquad h(n) = \delta(n+1) + 2\delta(n) + 2\delta(n-1) + \delta(n-2)$$
>
> Áp dụng tính chất giao hoán và dịch:
>
> $$y(n) = h(n) * x(n) = u(-n-1) + 2u(-n) + 2u(-n+1) + u(-n+2)$$
>
> Xét từng miền giá trị của $n$:
>
> - $n \le -1$: cả bốn hàm $u$ đều bằng $1$, nên $y(n) = 1 + 2 + 2 + 1 = 6$.
> - $n = 0$: $u(-1) = 0$, ba số hạng còn lại bằng $1$, nên $y(0) = 2 + 2 + 1 = 5$.
> - $n = 1$: chỉ $u(0) = u(1) = 1$, nên $y(1) = 2 + 1 = 3$.
> - $n = 2$: chỉ $u(0) = 1$, nên $y(2) = 1$.
> - $n \ge 3$: cả bốn số hạng đều bằng $0$, nên $y(n) = 0$.
>
> Vậy:
>
> $$y(n) = \begin{cases} 6 & n \le -1 \\ 5 & n = 0 \\ 3 & n = 1 \\ 1 & n = 2 \\ 0 & n \ge 3 \end{cases}$$

#### Đề bài

**Bài tập 1-8.** Đáp ứng xung của một hệ thống tuyến tính bất biến được cho bởi:

$$h(n) = \begin{cases} \alpha^n & n \ge 0 \\ 0 & n < 0 \end{cases} \qquad (0 < \alpha < 1)$$

Hãy tìm đáp ứng ra của hệ thống này với kích thích $x(n) = \text{rect}_N(n)$.

> **Question #1: Đáp ứng ra của hệ $h(n) = \alpha^n u(n)$ với xung chữ nhật $\text{rect}_N(n)$**
>
> Tính $y(n) = x(n) * h(n)$ trên cả ba miền: $n < 0$, $0 \le n \le N - 1$ và $n \ge N$.

> **Answer #1: Đáp ứng ra của hệ $h(n) = \alpha^n u(n)$ với xung chữ nhật $\text{rect}_N(n)$**
>
> Theo định nghĩa tích chập:
>
> $$y(n) = \sum_{k=-\infty}^{\infty} x(k)\,h(n-k) = \sum_{k=0}^{N-1} h(n-k)$$
>
> Vì $h(n-k) = \alpha^{n-k}$ khi $n - k \ge 0 \iff k \le n$, nên ta xét ba trường hợp:
>
> - **Với $n < 0$:** không có giá trị $k \in [0, N-1]$ nào thỏa $k \le n$, do đó $y(n) = 0$.
> - **Với $0 \le n \le N - 1$:** $k$ chạy từ $0$ đến $n$. Đặt $m = n - k$:
>
> $$y(n) = \sum_{k=0}^{n} \alpha^{n-k} = \sum_{m=0}^{n} \alpha^m = \frac{1 - \alpha^{n+1}}{1 - \alpha}$$
>
> - **Với $n \ge N$:** $k$ chạy hết đoạn $[0, N-1]$. Đặt $m = N - 1 - k$:
>
> $$y(n) = \sum_{k=0}^{N-1} \alpha^{n-k} = \alpha^{n-N+1} \sum_{m=0}^{N-1} \alpha^m = \alpha^{n-N+1}\,\frac{1 - \alpha^N}{1 - \alpha}$$
>
> Kết luận:
>
> $$y(n) = \begin{cases} 0 & n < 0 \\ \dfrac{1 - \alpha^{n+1}}{1 - \alpha} & 0 \le n \le N - 1 \\ \alpha^{n-N+1}\,\dfrac{1 - \alpha^N}{1 - \alpha} & n \ge N \end{cases}$$

#### Đề bài

**Bài tập 1-9.** Cho hai hệ thống tuyến tính bất biến ghép nối tiếp với nhau như sơ đồ sau:

<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 420 80" width="420" height="80">
  <g stroke="currentColor" fill="none" stroke-width="1.5">
    <line x1="20" y1="36" x2="115" y2="36"/>
    <polygon points="115,36 107,32 107,40" fill="currentColor" stroke="none"/>
    <rect x="115" y="16" width="70" height="40"/>
    <line x1="185" y1="36" x2="235" y2="36"/>
    <polygon points="235,36 227,32 227,40" fill="currentColor" stroke="none"/>
    <rect x="235" y="16" width="70" height="40"/>
    <line x1="305" y1="36" x2="400" y2="36"/>
    <polygon points="400,36 392,32 392,40" fill="currentColor" stroke="none"/>
  </g>
  <g fill="currentColor" font-family="sans-serif" font-size="13">
    <text x="50" y="56">x(n)</text>
    <text x="150" y="41" text-anchor="middle">h₁(n)</text>
    <text x="270" y="41" text-anchor="middle">h₂(n)</text>
    <text x="345" y="56">y(n)</text>
  </g>
</svg>

Với $h_1(n) = 2^n$ (mọi $n$) và $h_2(n) = \left(\frac{1}{3}\right)^n u(n)$.

> **Question #1: Đáp ứng xung của hệ thống tổng quát**
>
> Tìm đáp ứng xung $h(n)$ của hệ thống ghép nối tiếp gồm $h_1(n)$ và $h_2(n)$.

> **Answer #1: Đáp ứng xung của hệ thống tổng quát**
>
> Hai hệ LTI ghép nối tiếp có đáp ứng xung tương đương là tích chập:
>
> $$h(n) = h_2(n) * h_1(n) = \sum_{k=-\infty}^{\infty} h_2(k)\,h_1(n-k)$$
>
> Vì $h_2(k) = \left(\frac{1}{3}\right)^k u(k)$ chỉ khác $0$ với $k \ge 0$, còn $h_1(n-k) = 2^{n-k}$ với mọi $n, k$:
>
> $$h(n) = \sum_{k=0}^{\infty} \left(\frac{1}{3}\right)^k 2^{n-k} = 2^n \sum_{k=0}^{\infty} \left(\frac{1}{6}\right)^k$$
>
> Do $\left|\frac{1}{6}\right| < 1$, cấp số nhân lùi vô hạn hội tụ về $\frac{1}{1 - 1/6} = \frac{6}{5}$. Vậy với mọi $n$:
>
> $$h(n) = \frac{6}{5} \cdot 2^n$$

> **Question #2: Nhận xét tính nhân quả của $h_1(n)$, $h_2(n)$ và $h(n)$**
>
> Xét tính nhân quả của từng hệ thống con $h_1(n)$, $h_2(n)$ và hệ thống tổng quát $h(n)$.

> **Answer #2: Nhận xét tính nhân quả của $h_1(n)$, $h_2(n)$ và $h(n)$**
>
> Một hệ thống LTI là nhân quả khi và chỉ khi đáp ứng xung thỏa $h(n) = 0$ với mọi $n < 0$:
>
> - $h_1(n) = 2^n \ne 0$ với mọi $n < 0$ $\implies$ hệ $h_1(n)$ **không nhân quả**.
> - $h_2(n) = \left(\frac{1}{3}\right)^n u(n) = 0$ với mọi $n < 0$ $\implies$ hệ $h_2(n)$ **nhân quả**.
> - $h(n) = \frac{6}{5} \cdot 2^n \ne 0$ với mọi $n < 0$ $\implies$ hệ thống tổng quát $h(n)$ **không nhân quả**.

#### Đề bài

**Bài tập 1-10.** Cho hai tín hiệu rời rạc $x_1(n) = \text{rect}_4(n)$, $x_2(n) = u(n)$ và hai hệ thống LTI có đáp ứng xung $g(n) = \text{rect}_4(n)$, $h(n) = \text{rect}_4(n+1)$. Hãy tìm đáp ứng ra của từng hệ thống với từng dãy vào và nhận xét tính nhân quả của chúng.

> **Question #1: Đáp ứng ra của $g(n)$ và $h(n)$ với $x_1(n) = \text{rect}_4(n)$**
>
> Tính $y_{g1}(n) = g(n) * x_1(n)$ và $y_{h1}(n) = h(n) * x_1(n)$.

> **Answer #1: Đáp ứng ra của $g(n)$ và $h(n)$ với $x_1(n) = \text{rect}_4(n)$**
>
> Với $g(n) = \text{rect}_4(n)$ và $x_1(n) = \text{rect}_4(n)$, cả hai đều bằng $1$ trên $[0, 3]$ và bằng $0$ ở ngoài. Tích chập của hai xung chữ nhật bằng nhau có dạng tam giác đối xứng trên $[0, 6]$:
>
> $$y_{g1}(n) = \begin{cases} n + 1 & 0 \le n \le 3 \\ 7 - n & 4 \le n \le 6 \\ 0 & n \text{ còn lại} \end{cases}$$
>
> Tức là $y_{g1}(n) = \{1, 2, 3, 4, 3, 2, 1\}$ tại $n = 0, 1, 2, 3, 4, 5, 6$.
>
> Vì $h(n) = g(n + 1)$, theo tính chất dịch của tích chập:
>
> $$y_{h1}(n) = g(n + 1) * x_1(n) = y_{g1}(n + 1)$$
>
> Tức là $y_{h1}(n) = \{1, 2, 3, 4, 3, 2, 1\}$ tại $n = -1, 0, 1, 2, 3, 4, 5$ (và bằng $0$ với $n$ còn lại).

> **Question #2: Đáp ứng ra của $g(n)$ và $h(n)$ với $x_2(n) = u(n)$**
>
> Tính $y_{g2}(n) = g(n) * x_2(n)$ và $y_{h2}(n) = h(n) * x_2(n)$.

> **Answer #2: Đáp ứng ra của $g(n)$ và $h(n)$ với $x_2(n) = u(n)$**
>
> Với $g(n) = \text{rect}_4(n)$:
>
> $$y_{g2}(n) = \sum_{k=0}^{3} u(n - k) = \begin{cases} 0 & n < 0 \\ n + 1 & 0 \le n \le 3 \\ 4 & n \ge 4 \end{cases}$$
>
> Với $h(n) = g(n + 1)$, dịch trái $1$ mẫu kết quả trên:
>
> $$y_{h2}(n) = y_{g2}(n + 1) = \begin{cases} 0 & n < -1 \\ n + 2 & -1 \le n \le 2 \\ 4 & n \ge 3 \end{cases}$$

> **Question #3: Nhận xét tính nhân quả của $g(n)$ và $h(n)$**
>
> Hai hệ thống $g(n) = \text{rect}_4(n)$ và $h(n) = \text{rect}_4(n+1)$ có nhân quả không? Giải thích.

> **Answer #3: Nhận xét tính nhân quả của $g(n)$ và $h(n)$**
>
> - $g(n) = \text{rect}_4(n)$ chỉ khác $0$ trên $0 \le n \le 3$ (bằng $0$ với mọi $n < 0$) $\implies$ hệ $g(n)$ **nhân quả**.
> - $h(n) = \text{rect}_4(n+1)$ khác $0$ trên $-1 \le n \le 2$, trong đó $h(-1) = 1 \ne 0$ $\implies$ hệ $h(n)$ **không nhân quả**.

#### Đề bài

**Bài tập 1-11.** Cho hệ thống tuyến tính bất biến có đáp ứng ra:

$$y(n) = x(n) + \frac{1}{2}x(n-1) + \dots + \left(\frac{1}{2}\right)^m x(n-m) + \dots$$

Hãy tìm đáp ứng xung $h(n)$ và nhận xét tính nhân quả, tính ổn định của hệ thống.

> **Question #1: Tìm đáp ứng xung $h(n)$ từ phương trình vào-ra**
>
> Tìm đáp ứng xung $h(n)$ của hệ thống đã cho.

> **Answer #1: Tìm đáp ứng xung $h(n)$ từ phương trình vào-ra**
>
> Viết lại đáp ứng ra dưới dạng tổng tích chập:
>
> $$y(n) = \sum_{m=0}^{\infty} \left(\frac{1}{2}\right)^m x(n-m)$$
>
> Đối chiếu với công thức $y(n) = \sum_{m=-\infty}^{\infty} h(m)\,x(n-m)$ (hoặc kích thích trực tiếp $x(n) = \delta(n)$), ta thu được:
>
> $$h(n) = \begin{cases} \left(\dfrac{1}{2}\right)^n & n \ge 0 \\ 0 & n < 0 \end{cases} = \left(\frac{1}{2}\right)^n u(n)$$

> **Question #2: Nhận xét tính nhân quả và tính ổn định**
>
> Hệ thống có nhân quả và ổn định không? Chứng minh bằng tiêu chuẩn trên $h(n)$.

> **Answer #2: Nhận xét tính nhân quả và tính ổn định**
>
> - **Tính nhân quả:** $h(n) = 0$ với mọi $n < 0$ $\implies$ hệ thống **nhân quả**.
> - **Tính ổn định (BIBO):** xét tổng trị tuyệt đối đáp ứng xung:
>
> $$\sum_{n=-\infty}^{\infty} |h(n)| = \sum_{n=0}^{\infty} \left(\frac{1}{2}\right)^n = \frac{1}{1 - \frac{1}{2}} = 2 < \infty$$
>
> Vậy hệ thống **ổn định**.

#### Đề bài

**Bài tập 1-12.** Giả sử $e(n) = \alpha^n$ với mọi $n$ ($\alpha$ là hằng số), và $x(n), y(n)$ là hai tín hiệu bất kỳ. Chứng minh rằng:

$$[e(n)\cdot x(n)] * [e(n)\cdot y(n)] = e(n)\,[x(n) * y(n)]$$

> **Question #1: Chứng minh tính chất nhân với hàm mũ trong tích chập**
>
> Trình bày các bước chứng minh đẳng thức $[e(n)x(n)] * [e(n)y(n)] = e(n)[x(n) * y(n)]$ với $e(n) = \alpha^n$ ($\forall n$).

> **Answer #1: Chứng minh tính chất nhân với hàm mũ trong tích chập**
>
> Biến đổi vế trái theo định nghĩa tích chập:
>
> $$\begin{aligned} [e(n)x(n)] * [e(n)y(n)] &= \sum_{k=-\infty}^{\infty} [e(k)x(k)]\,[e(n-k)y(n-k)] \\ &= \sum_{k=-\infty}^{\infty} \alpha^k x(k)\,\alpha^{n-k} y(n-k) \end{aligned}$$
>
> Do $\alpha^k \cdot \alpha^{n-k} = \alpha^n$ không phụ thuộc vào biến lấy tổng $k$, ta đưa $\alpha^n$ ra ngoài dấu tổng:
>
> $$= \alpha^n \sum_{k=-\infty}^{\infty} x(k)\,y(n-k) = e(n)\,[x(n) * y(n)]$$
>
> Đẳng thức đã được chứng minh.

#### Đề bài

**Bài tập 1-13.** Cho hệ thống tuyến tính bất biến có đáp ứng xung $h(n)$, kích thích vào $x(n)$ và đáp ứng ra $y(n)$ thỏa:

- $h(n) \ne 0$ khi $N_0 \le n \le N_1$ (bằng $0$ với $n$ còn lại)
- $x(n) \ne 0$ khi $N_2 \le n \le N_3$ (bằng $0$ với $n$ còn lại)
- $y(n) \ne 0$ khi $N_4 \le n \le N_5$ (bằng $0$ với $n$ còn lại)

Biết $N_0 < N_2 < N_1 < N_3$. Hãy tìm $N_4$ và $N_5$ theo $N_0, N_1, N_2, N_3$.

> **Question #1: Xác định cận dưới $N_4$ và cận trên $N_5$ của tích chập**
>
> Biểu diễn $N_4$ và $N_5$ theo $N_0, N_1, N_2, N_3$ và giải thích tại sao thứ tự $N_0 < N_2 < N_1 < N_3$ không làm thay đổi công thức hai biên.

> **Answer #1: Xác định cận dưới $N_4$ và cận trên $N_5$ của tích chập**
>
> Theo định nghĩa tích chập:
>
> $$y(n) = \sum_{k=-\infty}^{\infty} h(k)\,x(n-k)$$
>
> Một số hạng $h(k)x(n-k)$ chỉ có thể khác $0$ khi đồng thời xảy ra:
>
> $$N_0 \le k \le N_1 \qquad \text{và} \qquad N_2 \le n - k \le N_3$$
>
> Cộng hai bất đẳng thức theo từng vế (khử biến $k$), ta thu được điều kiện của $n$:
>
> $$N_0 + N_2 \le n \le N_1 + N_3$$
>
> Kiểm tra tại hai đầu mút:
>
> - Tại $n = N_0 + N_2$: chỉ duy nhất $k = N_0$ cho $y(N_0 + N_2) = h(N_0)x(N_2) \ne 0$.
> - Tại $n = N_1 + N_3$: chỉ duy nhất $k = N_1$ cho $y(N_1 + N_3) = h(N_1)x(N_3) \ne 0$.
>
> Vậy không phụ thuộc vào việc hai đoạn có chồng lấn ($N_0 < N_2 < N_1 < N_3$) hay không, ta luôn có:
>
> $$N_4 = N_0 + N_2, \qquad N_5 = N_1 + N_3$$

#### Đề bài

**Bài tập 1-14.** Cho hai hệ thống tuyến tính bất biến $h_1(n)$ và $h_2(n)$ ghép nối tiếp nhau với:

$$h_1(n) = h_2(n) = u(n) - u(n - 3)$$

Hãy tìm đáp ứng xung $h(n)$ của hệ thống tổng quát và nhận xét tính ổn định, tính nhân quả của chúng.

> **Question #1: Tìm đáp ứng xung tổng quát $h(n)$**
>
> Tính $h(n) = h_1(n) * h_2(n)$ với $h_1(n) = h_2(n) = u(n) - u(n-3)$.

> **Answer #1: Tìm đáp ứng xung tổng quát $h(n)$**
>
> Nhận xét $h_1(n) = h_2(n) = \text{rect}_3(n) = \delta(n) + \delta(n-1) + \delta(n-2)$.
>
> Khi ghép nối tiếp:
>
> $$h(n) = h_1(n) * h_2(n) = \text{rect}_3(n) * \text{rect}_3(n) = h_2(n) + h_2(n-1) + h_2(n-2)$$
>
> Lập bảng từng mẫu:
>
> | $n$ | $0$ | $1$ | $2$ | $3$ | $4$ |
> |---|---|---|---|---|---|
> | $h_2(n)$ | $1$ | $1$ | $1$ | $0$ | $0$ |
> | $h_2(n-1)$ | $0$ | $1$ | $1$ | $1$ | $0$ |
> | $h_2(n-2)$ | $0$ | $0$ | $1$ | $1$ | $1$ |
> | $h(n)$ | $1$ | $2$ | $3$ | $2$ | $1$ |
>
> Vậy $h(n) = \{1, 2, 3, 2, 1\}$ tại $n = 0, 1, 2, 3, 4$ và $h(n) = 0$ với các $n$ còn lại.

> **Question #2: Nhận xét tính nhân quả và tính ổn định**
>
> Các hệ thống $h_1(n)$, $h_2(n)$ và $h(n)$ có nhân quả và ổn định không?

> **Answer #2: Nhận xét tính nhân quả và tính ổn định**
>
> - **Tính nhân quả:** $h_1(n) = h_2(n) = 0$ và $h(n) = 0$ với mọi $n < 0$ $\implies$ cả ba hệ đều **nhân quả**.
> - **Tính ổn định:** cả ba đáp ứng xung đều có chiều dài hữu hạn nên tổng trị tuyệt đối hữu hạn:
>
> $$\sum_{n=-\infty}^{\infty} |h_1(n)| = \sum_{n=-\infty}^{\infty} |h_2(n)| = 3 < \infty, \qquad \sum_{n=-\infty}^{\infty} |h(n)| = 1 + 2 + 3 + 2 + 1 = 9 < \infty$$
>
> Vậy cả $h_1, h_2$ và hệ tổng quát $h$ đều **ổn định**.


#### Đề bài

**Bài tập 1-15.** Cho hai tín hiệu rời rạc:

$$x_1(n) = \frac{1}{2}\text{rect}_2(n) + u(n-2), \qquad x_2(n) = \frac{1}{2}u(n)$$

và bốn hệ thống tuyến tính bất biến có đáp ứng xung:

- $h_1(n) = \text{rect}_9(n + 3)$ (bằng $1$ trên $-3 \le n \le 5$)
- $h_2(n) = \text{rect}_6(n)$ (bằng $1$ trên $0 \le n \le 5$)
- $h_3(n) = \text{rect}_3(n - 3)$ (bằng $1$ trên $3 \le n \le 5$)
- $h_4(n) = \text{rect}_3(n + 3)$ (bằng $1$ trên $-3 \le n \le -1$)

Tìm đáp ứng ra của từng hệ thống với $x_1(n)$ và $x_2(n)$, sau đó nhận xét tính nhân quả và tính ổn định.

> **Question #1: Đáp ứng ra của hệ thống $h_1(n) = \text{rect}_9(n+3)$**
>
> Tính $y_{11}(n) = h_1(n) * x_1(n)$ và $y_{12}(n) = h_1(n) * x_2(n)$.

> **Answer #1: Đáp ứng ra của hệ thống $h_1(n) = \text{rect}_9(n+3)$**
>
> Lưu ý $x_1(n) = 0$ ($n < 0$), $x_1(0) = x_1(1) = \frac{1}{2}$, và $x_1(n) = 1$ ($n \ge 2$). Vì $h_1(k) = 1$ với $-3 \le k \le 5$, nên:
>
> $$y_{11}(n) = \sum_{k=-3}^{5} x_1(n-k) = \sum_{m=n-5}^{n+3} x_1(m)$$
>
> Cộng dồn giá trị $x_1(m)$ trong cửa sổ $[n-5, n+3]$ (độ dài $9$):
>
> - $n \le -4$: $y_{11}(n) = 0$.
> - $n = -3 \dots 6$: lập bảng được:
>
> | $n$ | $-3$ | $-2$ | $-1$ | $0$ | $1$ | $2$ | $3$ | $4$ | $5$ | $6$ |
> |---|---|---|---|---|---|---|---|---|---|---|
> | $y_{11}(n)$ | $\frac{1}{2}$ | $1$ | $2$ | $3$ | $4$ | $5$ | $6$ | $7$ | $8$ | $\frac{17}{2}$ |
>
> - $n \ge 7$: toàn bộ cửa sổ nằm ở $m \ge 2$, nên $y_{11}(n) = 9$.
>
> Tương tự với $x_2(n) = \frac{1}{2}u(n)$:
>
> $$y_{12}(n) = \frac{1}{2}\sum_{m=n-5}^{n+3} u(m) = \begin{cases} 0 & n \le -4 \\ \dfrac{n + 4}{2} & -3 \le n \le 5 \\ \dfrac{9}{2} & n \ge 6 \end{cases}$$

> **Question #2: Đáp ứng ra của hệ thống $h_2(n) = \text{rect}_6(n)$**
>
> Tính $y_{21}(n) = h_2(n) * x_1(n)$ và $y_{22}(n) = h_2(n) * x_2(n)$.

> **Answer #2: Đáp ứng ra của hệ thống $h_2(n) = \text{rect}_6(n)$**
>
> Vì $h_2(k) = 1$ với $0 \le k \le 5$:
>
> $$y_{21}(n) = \sum_{m=n-5}^{n} x_1(m)$$
>
> - $n \le -1$: $y_{21}(n) = 0$.
> - $n = 0 \dots 6$:
>
> | $n$ | $0$ | $1$ | $2$ | $3$ | $4$ | $5$ | $6$ |
> |---|---|---|---|---|---|---|---|
> | $y_{21}(n)$ | $\frac{1}{2}$ | $1$ | $2$ | $3$ | $4$ | $5$ | $\frac{11}{2}$ |
>
> - $n \ge 7$: $y_{21}(n) = 6$.
>
> Với $x_2(n) = \frac{1}{2}u(n)$:
>
> $$y_{22}(n) = \frac{1}{2}\sum_{m=n-5}^{n} u(m) = \begin{cases} 0 & n \le -1 \\ \dfrac{n + 1}{2} & 0 \le n \le 5 \\ 3 & n \ge 6 \end{cases}$$

> **Question #3: Đáp ứng ra của hệ thống $h_3(n) = \text{rect}_3(n-3)$**
>
> Tính $y_{31}(n) = h_3(n) * x_1(n)$ và $y_{32}(n) = h_3(n) * x_2(n)$.

> **Answer #3: Đáp ứng ra của hệ thống $h_3(n) = \text{rect}_3(n-3)$**
>
> Vì $h_3(k) = 1$ với $3 \le k \le 5$:
>
> $$y_{31}(n) = \sum_{m=n-5}^{n-3} x_1(m)$$
>
> - $n \le 2$: $y_{31}(n) = 0$.
> - $n = 3 \dots 6$:
>
> | $n$ | $3$ | $4$ | $5$ | $6$ |
> |---|---|---|---|---|
> | $y_{31}(n)$ | $\frac{1}{2}$ | $1$ | $2$ | $\frac{5}{2}$ |
>
> - $n \ge 7$: $y_{31}(n) = 3$.
>
> Với $x_2(n) = \frac{1}{2}u(n)$:
>
> $$y_{32}(n) = \begin{cases} 0 & n \le 2 \\ \dfrac{1}{2} & n = 3 \\ 1 & n = 4 \\ \dfrac{3}{2} & n \ge 5 \end{cases}$$

> **Question #4: Đáp ứng ra của hệ thống $h_4(n) = \text{rect}_3(n+3)$**
>
> Tính $y_{41}(n) = h_4(n) * x_1(n)$ và $y_{42}(n) = h_4(n) * x_2(n)$.

> **Answer #4: Đáp ứng ra của hệ thống $h_4(n) = \text{rect}_3(n+3)$**
>
> Nhận xét $h_4(n) = \text{rect}_3(n+3) = h_3(n+6)$, do đó theo tính chất dịch của tích chập chỉ cần dịch trái $6$ mẫu kết quả của hệ $h_3(n)$:
>
> $$y_{41}(n) = y_{31}(n + 6), \qquad y_{42}(n) = y_{32}(n + 6)$$
>
> Cụ thể với $x_1(n)$: $y_{41}(n) = 0$ ($n \le -4$); tại $n = -3, -2, -1, 0$ nhận giá trị $\frac{1}{2}, 1, 2, \frac{5}{2}$; và $y_{41}(n) = 3$ ($n \ge 1$).
>
> Cụ thể với $x_2(n)$:
>
> $$y_{42}(n) = \begin{cases} 0 & n \le -4 \\ \dfrac{1}{2} & n = -3 \\ 1 & n = -2 \\ \dfrac{3}{2} & n \ge -1 \end{cases}$$

> **Question #5: Nhận xét tính nhân quả và tính ổn định của $h_1, h_2, h_3, h_4$**
>
> Trong bốn hệ thống $h_1, h_2, h_3, h_4$, hệ nào nhân quả, hệ nào không nhân quả, và hệ nào ổn định?

> **Answer #5: Nhận xét tính nhân quả và tính ổn định của $h_1, h_2, h_3, h_4$**
>
> - **Tính nhân quả** ($h(n) = 0$ với mọi $n < 0$):
>   - $h_2(n)$ (khác $0$ trên $[0, 5]$) và $h_3(n)$ (khác $0$ trên $[3, 5]$): **nhân quả**.
>   - $h_1(n)$ (khác $0$ trên $[-3, 5]$) và $h_4(n)$ (khác $0$ trên $[-3, -1]$): **không nhân quả** (đều khác $0$ tại $n = -3, -2, -1$).
> - **Tính ổn định:** cả bốn đáp ứng xung đều có chiều dài hữu hạn ($\sum|h_1|=9$, $\sum|h_2|=6$, $\sum|h_3|=3$, $\sum|h_4|=3$), đều nhỏ hơn $\infty$ $\implies$ cả bốn hệ thống đều **ổn định**.

#### Đề bài

**Bài tập 1-16.** Hãy kiểm tra tính ổn định và tính nhân quả của các hệ thống tuyến tính bất biến có đáp ứng xung:

- $h_1(n) = \dfrac{1}{n(n+1)}[u(n-1) - u(n-11)]$
- $h_2(n) = \dfrac{1}{n(n+1)}u(n-1)$

> **Question #1: Kiểm tra tính nhân quả và ổn định của $h_1(n)$**
>
> Hệ thống $h_1(n) = \frac{1}{n(n+1)}[u(n-1) - u(n-11)]$ có nhân quả và ổn định không? Tính $\sum_{n=-\infty}^{\infty}|h_1(n)|$.

> **Answer #1: Kiểm tra tính nhân quả và ổn định của $h_1(n)$**
>
> Ta thấy $u(n-1) - u(n-11) = 1$ khi $1 \le n \le 10$ và bằng $0$ với $n$ còn lại.
>
> - **Tính nhân quả:** $h_1(n) = 0$ với mọi $n < 1$ (do đó bằng $0$ với mọi $n < 0$) $\implies$ hệ **nhân quả**.
> - **Tính ổn định:** tách phân thức $\frac{1}{n(n+1)} = \frac{1}{n} - \frac{1}{n+1}$ (tổng sai phân triệt tiêu):
>
> $$\sum_{n=-\infty}^{\infty} |h_1(n)| = \sum_{n=1}^{10} \left(\frac{1}{n} - \frac{1}{n+1}\right) = 1 - \frac{1}{11} = \frac{10}{11} < \infty$$
>
> Vậy hệ thống **ổn định**.

> **Question #2: Kiểm tra tính nhân quả và ổn định của $h_2(n)$**
>
> Hệ thống $h_2(n) = \frac{1}{n(n+1)}u(n-1)$ có nhân quả và ổn định không? Tính $\sum_{n=-\infty}^{\infty}|h_2(n)|$.

> **Answer #2: Kiểm tra tính nhân quả và ổn định của $h_2(n)$**
>
> - **Tính nhân quả:** $h_2(n) = 0$ với mọi $n < 1$ $\implies$ hệ **nhân quả**.
> - **Tính ổn định:** dùng công thức tổng sai phân triệt tiêu:
>
> $$\sum_{n=-\infty}^{\infty} |h_2(n)| = \sum_{n=1}^{\infty} \frac{1}{n(n+1)} = \lim_{N \to \infty} \sum_{n=1}^{N} \left(\frac{1}{n} - \frac{1}{n+1}\right) = \lim_{N \to \infty} \left(1 - \frac{1}{N+1}\right) = 1 < \infty$$
>
> Vậy hệ thống **ổn định**.

#### Đề bài

**Bài tập 1-17.** Hãy kiểm tra tính ổn định của các hệ thống tuyến tính bất biến có đáp ứng xung sau (gợi ý: dùng tiêu chuẩn chuỗi Riemann $\sum_{n=1}^{\infty} \frac{1}{n^{\alpha}}$ hội tụ khi và chỉ khi $\alpha > 1$):

- $h_1(n) = \dfrac{1}{n}u(n-1)$
- $h_2(n) = (-1)^n \dfrac{1}{n}u(n-1)$
- $h_3(n) = \dfrac{1}{\sqrt{n}}u(n-1)$
- $h_4(n) = \dfrac{1}{n^2}u(n-1)$

> **Question #1: Xét ổn định của $h_1(n) = \frac{1}{n}u(n-1)$**
>
> Hệ thống $h_1(n) = \frac{1}{n}u(n-1)$ có ổn định BIBO không? Giải thích.

> **Answer #1: Xét ổn định của $h_1(n) = \frac{1}{n}u(n-1)$**
>
> Xét tổng trị tuyệt đối đáp ứng xung:
>
> $$\sum_{n=-\infty}^{\infty} |h_1(n)| = \sum_{n=1}^{\infty} \frac{1}{n}$$
>
> Đây là chuỗi Riemann với $\alpha = 1 \le 1$ (chuỗi điều hòa) nên phân kỳ ra $+\infty$.
>
> **Kết luận:** Hệ thống **không ổn định**.

> **Question #2: Xét ổn định của $h_2(n) = (-1)^n \frac{1}{n}u(n-1)$**
>
> Hệ thống $h_2(n) = (-1)^n \frac{1}{n}u(n-1)$ có ổn định BIBO không? Giải thích bẫy thường gặp.

> **Answer #2: Xét ổn định của $h_2(n) = (-1)^n \frac{1}{n}u(n-1)$**
>
> Điều kiện cần và đủ để hệ LTI ổn định BIBO là hội tụ **tuyệt đối**: $\sum_{n=-\infty}^{\infty} |h_2(n)| < \infty$.
>
> $$\sum_{n=-\infty}^{\infty} |h_2(n)| = \sum_{n=1}^{\infty} \left|\frac{(-1)^n}{n}\right| = \sum_{n=1}^{\infty} \frac{1}{n} = +\infty$$
>
> Dù chuỗi đan dấu $\sum_{n=1}^{\infty} \frac{(-1)^n}{n} = -\ln 2$ hội tụ có điều kiện, nhưng tổng trị tuyệt đối vẫn phân kỳ.
>
> **Kết luận:** Hệ thống **không ổn định**.

> **Question #3: Xét ổn định của $h_3(n) = \frac{1}{\sqrt{n}}u(n-1)$**
>
> Hệ thống $h_3(n) = \frac{1}{\sqrt{n}}u(n-1)$ có ổn định BIBO không? Giải thích.

> **Answer #3: Xét ổn định của $h_3(n) = \frac{1}{\sqrt{n}}u(n-1)$**
>
> $$\sum_{n=-\infty}^{\infty} |h_3(n)| = \sum_{n=1}^{\infty} \frac{1}{n^{1/2}}$$
>
> Đây là chuỗi Riemann với $\alpha = \frac{1}{2} \le 1$ nên phân kỳ ra $+\infty$.
>
> **Kết luận:** Hệ thống **không ổn định**.

> **Question #4: Xét ổn định của $h_4(n) = \frac{1}{n^2}u(n-1)$**
>
> Hệ thống $h_4(n) = \frac{1}{n^2}u(n-1)$ có ổn định BIBO không? Giải thích.

> **Answer #4: Xét ổn định của $h_4(n) = \frac{1}{n^2}u(n-1)$**
>
> $$\sum_{n=-\infty}^{\infty} |h_4(n)| = \sum_{n=1}^{\infty} \frac{1}{n^2} = \frac{\pi^2}{6} < \infty$$
>
> Đây là chuỗi Riemann với $\alpha = 2 > 1$ nên hội tụ.
>
> **Kết luận:** Hệ thống **ổn định**.

#### Đề bài

**Bài tập 1-18.** Hãy tính tích chập $x_3(n) = x_1(n) * x_2(n)$ cho sáu cặp tín hiệu từ câu a) đến câu f).

> **Question #1: Tích chập câu a**
>
> Tính $x_3(n) = x_1(n) * x_2(n)$ với:
>
> $$x_1(n) = \begin{cases} n & 0 \le n \le 4 \\ 0 & n \text{ còn lại} \end{cases}, \qquad x_2(n) = \text{rect}_6(n)$$

> **Answer #1: Tích chập câu a**
>
> Ta có $x_1(n) = \{0, 1, 2, 3, 4\}$ tại $n = 0, 1, 2, 3, 4$ (thực tế khác $0$ trên $[1, 4]$), và $x_2(n) = 1$ trên $[0, 5]$.
>
> $$x_3(n) = \sum_{k=1}^{4} k\,x_2(n - k)$$
>
> Dãy $x_3(n)$ chỉ khác $0$ trên $[1 + 0, 4 + 5] = [1, 9]$:
>
> | $n$ | $1$ | $2$ | $3$ | $4$ | $5$ | $6$ | $7$ | $8$ | $9$ |
> |---|---|---|---|---|---|---|---|---|---|
> | $x_3(n)$ | $1$ | $1+2=3$ | $1+2+3=6$ | $10$ | $10$ | $10$ | $2+3+4=9$ | $3+4=7$ | $4$ |
>
> Vậy $x_3(n) = \{1, 3, 6, 10, 10, 10, 9, 7, 4\}$ tại $n = 1 \dots 9$ (và bằng $0$ với $n$ còn lại).

> **Question #2: Tích chập câu b**
>
> Tính $x_3(n) = x_1(n) * x_2(n)$ với:
>
> $$x_1(n) = \text{rect}_7(n), \qquad x_2(n) = \begin{cases} 1 - \dfrac{n}{8} & 0 \le n \le 4 \\ 0 & n \text{ còn lại} \end{cases}$$

> **Answer #2: Tích chập câu b**
>
> Giá trị $x_2(k)$ tại $k = 0, 1, 2, 3, 4$ lần lượt là $1, \frac{7}{8}, \frac{6}{8}, \frac{5}{8}, \frac{4}{8}$. Do $x_1(n)$ bằng $1$ trên $[0, 6]$:
>
> $$x_3(n) = \sum_{k=\max(0,\,n-6)}^{\min(4,\,n)} x_2(k)$$
>
> Dãy $x_3(n)$ khác $0$ trên $[0, 6 + 4] = [0, 10]$:
>
> | $n$ | $0$ | $1$ | $2$ | $3$ | $4$ | $5$ | $6$ | $7$ | $8$ | $9$ | $10$ |
> |---|---|---|---|---|---|---|---|---|---|---|---|
> | $x_3(n)$ | $1$ | $\frac{15}{8}$ | $\frac{21}{8}$ | $\frac{13}{4}$ | $\frac{15}{4}$ | $\frac{15}{4}$ | $\frac{15}{4}$ | $\frac{11}{4}$ | $\frac{15}{8}$ | $\frac{9}{8}$ | $\frac{1}{2}$ |
>
> (Bằng $0$ với mọi $n$ ngoài đoạn $[0, 10]$.)

> **Question #3: Tích chập câu c**
>
> Tính $x_3(n) = x_1(n) * x_2(n)$ với:
>
> $$x_1(n) = \text{rect}_3(n - 2), \qquad x_2(n) = \text{rect}_5(n - 1)$$

> **Answer #3: Tích chập câu c**
>
> Ta có $x_1(n)$ bằng $1$ trên $[2, 4]$ (dài $3$), $x_2(n)$ bằng $1$ trên $[1, 5]$ (dài $5$). Tích chập có dạng hình thang cân trên $[2+1, 4+5] = [3, 9]$:
>
> $$x_3(n) = x_2(n-2) + x_2(n-3) + x_2(n-4)$$
>
> | $n$ | $3$ | $4$ | $5$ | $6$ | $7$ | $8$ | $9$ |
> |---|---|---|---|---|---|---|---|
> | $x_3(n)$ | $1$ | $2$ | $3$ | $3$ | $3$ | $2$ | $1$ |
>
> Vậy $x_3(n) = \{1, 2, 3, 3, 3, 2, 1\}$ tại $n = 3 \dots 9$ (và bằng $0$ với $n$ còn lại).

> **Question #4: Tích chập câu d**
>
> Tính $x_3(n) = x_1(n) * x_2(n)$ với:
>
> $$x_1(n) = u(n - 3), \qquad x_2(n) = \text{rect}_4(n - 1)$$

> **Answer #4: Tích chập câu d**
>
> Vì $x_2(k) = 1$ với $1 \le k \le 4$:
>
> $$x_3(n) = \sum_{k=1}^{4} u(n - k - 3) = \sum_{k=1}^{4} u(n - 3 - k)$$
>
> Đếm số chỉ số $k \in \{1, 2, 3, 4\}$ thỏa $k \le n - 3$:
>
> $$x_3(n) = \begin{cases} 0 & n \le 3 \\ n - 3 & 4 \le n \le 7 \\ 4 & n \ge 7 \end{cases}$$
>
> Tức là $x_3(n) = 0$ ($n \le 3$); $x_3(4) = 1, x_3(5) = 2, x_3(6) = 3$; và $x_3(n) = 4$ ($n \ge 7$).

> **Question #5: Tích chập câu e**
>
> Tính $x_3(n) = x_1(n) * x_2(n)$ với:
>
> $$x_1(n) = u(n - 2), \qquad x_2(n) = \begin{cases} 1 - \dfrac{n}{6} & 2 \le n \le 4 \\ 0 & n \text{ còn lại} \end{cases}$$

> **Answer #5: Tích chập câu e**
>
> Các giá trị của $x_2(k)$ là: $x_2(2) = \frac{4}{6} = \frac{2}{3}$, $x_2(3) = \frac{3}{6} = \frac{1}{2}$, $x_2(4) = \frac{2}{6} = \frac{1}{3}$.
>
> $$x_3(n) = \frac{2}{3}u(n-4) + \frac{1}{2}u(n-5) + \frac{1}{3}u(n-6)$$
>
> Xét từng miền giá trị của $n$:
>
> - $n \le 3$: $x_3(n) = 0$.
> - $n = 4$: $x_3(4) = \frac{2}{3}$.
> - $n = 5$: $x_3(5) = \frac{2}{3} + \frac{1}{2} = \frac{7}{6}$.
> - $n \ge 6$: $x_3(n) = \frac{2}{3} + \frac{1}{2} + \frac{1}{3} = \frac{3}{2}$.

> **Question #6: Tích chập câu f**
>
> Tính $x_3(n) = x_1(n) * x_2(n)$ với:
>
> $$x_1(n) = \delta(n-1) + \delta(n-2) + \delta(n-3), \qquad x_2(n) = \begin{cases} 1 - n & 0 \le n \le 3 \\ 0 & n \text{ còn lại} \end{cases}$$

> **Answer #6: Tích chập câu f**
>
> Ta có $x_2(n) = \{1, 0, -1, -2\}$ tại $n = 0, 1, 2, 3$. Dùng tính chất dịch của tích chập:
>
> $$x_3(n) = x_2(n-1) + x_2(n-2) + x_2(n-3)$$
>
> Lập bảng trên đoạn $[1, 6]$:
>
> | $n$ | $1$ | $2$ | $3$ | $4$ | $5$ | $6$ |
> |---|---|---|---|---|---|---|
> | $x_2(n-1)$ | $1$ | $0$ | $-1$ | $-2$ | $0$ | $0$ |
> | $x_2(n-2)$ | $0$ | $1$ | $0$ | $-1$ | $-2$ | $0$ |
> | $x_2(n-3)$ | $0$ | $0$ | $1$ | $0$ | $-1$ | $-2$ |
> | $x_3(n)$ | $1$ | $1$ | $0$ | $-3$ | $-3$ | $-2$ |
>
> Vậy $x_3(n) = \{1, 1, 0, -3, -3, -2\}$ tại $n = 1 \dots 6$ (và bằng $0$ với $n$ còn lại).

#### Đề bài

**Bài tập 1-19.** Hãy tìm đáp ứng ra $y(n)$ của hai hệ thống tuyến tính bất biến ở câu a) và câu b).

> **Question #1: Đáp ứng ra câu a**
>
> Tính $y(n) = x(n) * h(n)$ với:
>
> $$x(n) = \text{rect}_3(n + 1), \qquad h(n) = \begin{cases} 1 - \dfrac{n}{3} & 0 \le n \le 3 \\ 0 & n \text{ còn lại} \end{cases}$$

> **Answer #1: Đáp ứng ra câu a**
>
> Ta có $x(n) = \delta(n+1) + \delta(n) + \delta(n-1)$, và $h(n) = \{1, \frac{2}{3}, \frac{1}{3}, 0\}$ tại $n = 0, 1, 2, 3$ (thực tế khác $0$ trên $[0, 2]$).
>
> $$y(n) = h(n+1) + h(n) + h(n-1)$$
>
> Lập bảng trên đoạn $[-1, 3]$:
>
> | $n$ | $-1$ | $0$ | $1$ | $2$ | $3$ |
> |---|---|---|---|---|---|
> | $h(n+1)$ | $1$ | $\frac{2}{3}$ | $\frac{1}{3}$ | $0$ | $0$ |
> | $h(n)$ | $0$ | $1$ | $\frac{2}{3}$ | $\frac{1}{3}$ | $0$ |
> | $h(n-1)$ | $0$ | $0$ | $1$ | $\frac{2}{3}$ | $\frac{1}{3}$ |
> | $y(n)$ | $1$ | $\frac{5}{3}$ | $2$ | $1$ | $\frac{1}{3}$ |
>
> Vậy $y(n) = \left\{1, \frac{5}{3}, 2, 1, \frac{1}{3}\right\}$ tại $n = -1, 0, 1, 2, 3$ (và bằng $0$ với $n$ còn lại).

> **Question #2: Đáp ứng ra câu b**
>
> Tính $y(n) = x(n) * h(n)$ với:
>
> $$x(n) = \begin{cases} n & -1 \le n \le 2 \\ 0 & n \text{ còn lại} \end{cases}, \qquad h(n) = \text{rect}_4(n)$$

> **Answer #2: Đáp ứng ra câu b**
>
> Ta có $x(n) = -\delta(n+1) + \delta(n-1) + 2\delta(n-2)$ và $h(n)$ bằng $1$ trên $[0, 3]$.
>
> $$y(n) = -h(n+1) + h(n-1) + 2h(n-2)$$
>
> Lập bảng trên đoạn $[-1, 5]$:
>
> | $n$ | $-1$ | $0$ | $1$ | $2$ | $3$ | $4$ | $5$ |
> |---|---|---|---|---|---|---|---|
> | $-h(n+1)$ | $-1$ | $-1$ | $-1$ | $-1$ | $0$ | $0$ | $0$ |
> | $h(n-1)$ | $0$ | $0$ | $1$ | $1$ | $1$ | $1$ | $0$ |
> | $2h(n-2)$ | $0$ | $0$ | $0$ | $2$ | $2$ | $2$ | $2$ |
> | $y(n)$ | $-1$ | $-1$ | $0$ | $2$ | $3$ | $3$ | $2$ |
>
> Vậy $y(n) = \{-1, -1, 0, 2, 3, 3, 2\}$ tại $n = -1, 0, 1, 2, 3, 4, 5$ (và bằng $0$ với $n$ còn lại).

#### Đề bài

**Bài tập 1-20.** Hãy tìm đáp ứng ra của hai hệ thống tuyến tính bất biến ở câu a) và câu b).

> **Question #1: Đáp ứng ra câu a**
>
> Tính $y(n) = x(n) * h(n)$ với:
>
> $$x(n) = \text{rect}_3(n), \qquad h(n) = \begin{cases} 1 - \dfrac{n}{4} & -2 \le n \le 0 \\ 0 & n \text{ còn lại} \end{cases}$$

> **Answer #1: Đáp ứng ra câu a**
>
> Ta có $x(n) = \delta(n) + \delta(n-1) + \delta(n-2)$ và $h(n) = \{\frac{3}{2}, \frac{5}{4}, 1\}$ tại $n = -2, -1, 0$.
>
> $$y(n) = h(n) + h(n-1) + h(n-2)$$
>
> Lập bảng trên đoạn $[-2, 2]$:
>
> | $n$ | $-2$ | $-1$ | $0$ | $1$ | $2$ |
> |---|---|---|---|---|---|
> | $h(n)$ | $\frac{3}{2}$ | $\frac{5}{4}$ | $1$ | $0$ | $0$ |
> | $h(n-1)$ | $0$ | $\frac{3}{2}$ | $\frac{5}{4}$ | $1$ | $0$ |
> | $h(n-2)$ | $0$ | $0$ | $\frac{3}{2}$ | $\frac{5}{4}$ | $1$ |
> | $y(n)$ | $\frac{3}{2}$ | $\frac{11}{4}$ | $\frac{15}{4}$ | $\frac{9}{4}$ | $1$ |
>
> Vậy $y(n) = \left\{\frac{3}{2}, \frac{11}{4}, \frac{15}{4}, \frac{9}{4}, 1\right\}$ tại $n = -2, -1, 0, 1, 2$ (và bằng $0$ với $n$ còn lại).

> **Question #2: Đáp ứng ra câu b**
>
> Tính $y(n) = x(n) * h(n)$ với:
>
> $$x(n) = \text{rect}_3(n + 5), \qquad h(n) = \begin{cases} n + 1 & -3 \le n \le 0 \\ 0 & n \text{ còn lại} \end{cases}$$

> **Answer #2: Đáp ứng ra câu b**
>
> Ta có $x(n) = \delta(n+5) + \delta(n+4) + \delta(n+3)$ và $h(n) = \{-2, -1, 0, 1\}$ tại $n = -3, -2, -1, 0$.
>
> $$y(n) = h(n+5) + h(n+4) + h(n+3)$$
>
> Lập bảng trên đoạn $[-8, -3]$:
>
> | $n$ | $-8$ | $-7$ | $-6$ | $-5$ | $-4$ | $-3$ |
> |---|---|---|---|---|---|---|
> | $h(n+5)$ | $-2$ | $-1$ | $0$ | $1$ | $0$ | $0$ |
> | $h(n+4)$ | $0$ | $-2$ | $-1$ | $0$ | $1$ | $0$ |
> | $h(n+3)$ | $0$ | $0$ | $-2$ | $-1$ | $0$ | $1$ |
> | $y(n)$ | $-2$ | $-3$ | $-3$ | $0$ | $1$ | $1$ |
>
> Vậy $y(n) = \{-2, -3, -3, 0, 1, 1\}$ tại $n = -8, -7, -6, -5, -4, -3$ (và bằng $0$ với $n$ còn lại).

#### Đề bài

**Bài tập 1-21.** Hãy tính các tích chập $x_3(n) = x_1(n) * x_2(n)$ cho bốn trường hợp từ câu a) đến câu d). *(Lưu ý: ở câu c, sách in nhầm chú thích hình thành "Hình BT 2.21b" thay vì "Hình BT 1.21b".)*

> **Question #1: Tích chập câu a ($a^n u(n) * u(-n)$)**
>
> Tính $x_3(n) = x_1(n) * x_2(n)$ với $x_1(n) = a^n u(n)$ và $x_2(n) = u(-n)$. Nêu rõ điều kiện hội tụ.

> **Answer #1: Tích chập câu a ($a^n u(n) * u(-n)$)**
>
> Theo định nghĩa tích chập:
>
> $$x_3(n) = \sum_{k=-\infty}^{\infty} x_1(k)\,x_2(n-k) = \sum_{k=0}^{\infty} a^k\,u(k-n)$$
>
> Điều kiện $u(k-n) = 1 \iff k \ge n$, kết hợp $k \ge 0$ ta được $k \ge \max(0, n)$:
>
> $$x_3(n) = \sum_{k=\max(0,\,n)}^{\infty} a^k$$
>
> Tổng vô hạn này chỉ hội tụ khi $|a| < 1$ (nếu $|a| \ge 1$ thì tích chập không hội tụ):
>
> - Với $n \le 0$: $\max(0, n) = 0 \implies x_3(n) = \sum_{k=0}^{\infty} a^k = \dfrac{1}{1 - a}$.
> - Với $n > 0$: $\max(0, n) = n \implies x_3(n) = \sum_{k=n}^{\infty} a^k = \dfrac{a^n}{1 - a}$.
>
> Vậy (với $|a| < 1$):
>
> $$x_3(n) = \begin{cases} \dfrac{1}{1 - a} & n \le 0 \\ \dfrac{a^n}{1 - a} & n > 0 \end{cases}$$

> **Question #2: Tích chập câu b (Hình BT 1.21a)**
>
> Tính $x_3(n) = x_1(n) * x_2(n)$ theo dạng tổng quát với $N$ lẻ cho hai tín hiệu trên Hình BT 1.21a:
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 430 190" width="430" height="190">
>   <g stroke="currentColor" fill="none" stroke-width="1.4">
>     <line x1="30" y1="74" x2="395" y2="74"/>
>     <polygon points="395,74 388,70 388,78" fill="currentColor" stroke="none"/>
>     <line x1="90" y1="88" x2="90" y2="16"/>
>     <polygon points="90,16 86,23 94,23" fill="currentColor" stroke="none"/>
>     <line x1="185" y1="74" x2="280" y2="34" stroke-dasharray="5,4" stroke-width="1.2"/>
>     <line x1="280" y1="74" x2="280" y2="34"/>
>     <line x1="30" y1="166" x2="395" y2="166"/>
>     <polygon points="395,166 388,162 388,170" fill="currentColor" stroke="none"/>
>     <line x1="90" y1="180" x2="90" y2="108"/>
>     <polygon points="90,108 86,115 94,115" fill="currentColor" stroke="none"/>
>     <line x1="90" y1="126" x2="305" y2="166" stroke-dasharray="5,4" stroke-width="1.2"/>
>   </g>
>   <g fill="currentColor" stroke="none">
>     <circle cx="185" cy="74" r="3"/>
>     <circle cx="280" cy="34" r="3"/>
>     <circle cx="90" cy="126" r="3"/>
>     <circle cx="305" cy="166" r="3"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="11">
>     <text x="60" y="25">x₁(n)</text>
>     <text x="287" y="37">1</text>
>     <text x="86" y="89">0</text>
>     <text x="171" y="90">(N-1)/2</text>
>     <text x="270" y="90">N-1</text>
>     <text x="392" y="89">n</text>
>     <text x="60" y="117">x₂(n)</text>
>     <text x="76" y="130">1</text>
>     <text x="86" y="181">0</text>
>     <text x="301" y="181">N</text>
>     <text x="392" y="181">n</text>
>   </g>
> </svg>

> **Answer #2: Tích chập câu b (Hình BT 1.21a)**
>
> Từ hình vẽ (với $N$ lẻ để $M = \frac{N-1}{2}$ nguyên), phương trình hai đường thẳng là:
>
> $$x_1(n) = \begin{cases} \dfrac{2n}{N-1} - 1 & \dfrac{N-1}{2} \le n \le N - 1 \\ 0 & n \text{ còn lại} \end{cases}, \qquad x_2(n) = \begin{cases} 1 - \dfrac{n}{N} & 0 \le n \le N - 1 \\ 0 & n \text{ còn lại} \end{cases}$$
>
> (Tại $n = N$ thì $x_2(N) = 0$.) Đặt $k = M + j$ ($0 \le j \le M$, $2M = N - 1$) nên $x_1(M+j) = \frac{j}{M}$:
>
> $$x_3(n) = \sum_{k=\max(M,\,n-N+1)}^{\min(N-1,\,n)} \left(\frac{2k}{N-1} - 1\right)\left(1 - \frac{n-k}{N}\right)$$
>
> Áp dụng công thức $\sum_{j=0}^{m} j = \frac{m(m+1)}{2}$ và $\sum_{j=0}^{m} j^2 = \frac{m(m+1)(2m+1)}{6}$, ta xét ba miền khác $0$:
>
> - **Miền 1 ($\frac{N-1}{2} \le n \le N - 1$):** đặt $s = n - \frac{N-1}{2}$, biến $j$ chạy từ $0$ đến $s$:
>
> $$x_3(n) = \frac{s(s+1)(3N - s + 1)}{3N(N-1)}$$
>
> - **Miền 2 ($N \le n \le \frac{3N-3}{2}$):** biến $j$ chạy hết đoạn $0$ đến $M = \frac{N-1}{2}$:
>
> $$x_3(n) = \frac{(N+1)(11N - 3 - 6n)}{24N}$$
>
> - **Miền 3 ($\frac{3N-1}{2} \le n \le 2N - 2$):** biến $k$ chạy từ $n - N + 1$ đến $N - 1$. Đặt $k' = N - 1 - k$ và $m = 2N - 2 - n$:
>
> $$x_3(n) = \frac{(2N - 1 - n)(2N - n)(2n - N + 1)}{6N(N-1)}$$
>
> - Với $n < \frac{N-1}{2}$ hoặc $n > 2N - 2$: $x_3(n) = 0$.

> **Question #3: Tích chập câu c (Hình BT 1.21b)**
>
> Tính $x_3(n) = x_1(n) * x_2(n)$ theo dạng tổng quát cho hai tín hiệu trên Hình BT 1.21b *(sách in chú thích "Hình BT 2.21b")*:
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 430 215" width="430" height="215">
>   <g stroke="currentColor" fill="none" stroke-width="1.4">
>     <line x1="30" y1="62" x2="395" y2="62"/>
>     <polygon points="395,62 388,58 388,66" fill="currentColor" stroke="none"/>
>     <line x1="90" y1="112" x2="90" y2="14"/>
>     <polygon points="90,14 86,21 94,21" fill="currentColor" stroke="none"/>
>     <line x1="90" y1="96" x2="280" y2="28" stroke-dasharray="5,4" stroke-width="1.2"/>
>     <line x1="280" y1="62" x2="280" y2="28"/>
>     <line x1="30" y1="188" x2="395" y2="188"/>
>     <polygon points="395,188 388,184 388,192" fill="currentColor" stroke="none"/>
>     <line x1="90" y1="202" x2="90" y2="130"/>
>     <polygon points="90,130 86,137 94,137" fill="currentColor" stroke="none"/>
>     <line x1="90" y1="148" x2="305" y2="188" stroke-dasharray="5,4" stroke-width="1.2"/>
>   </g>
>   <g fill="currentColor" stroke="none">
>     <circle cx="90" cy="96" r="3"/>
>     <circle cx="280" cy="28" r="3"/>
>     <circle cx="90" cy="148" r="3"/>
>     <circle cx="305" cy="188" r="3"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="11">
>     <text x="60" y="23">x₁(n)</text>
>     <text x="76" y="32">1</text>
>     <text x="71" y="100">-1</text>
>     <text x="78" y="75">0</text>
>     <text x="270" y="78">N-1</text>
>     <text x="392" y="77">n</text>
>     <text x="60" y="139">x₂(n)</text>
>     <text x="76" y="152">1</text>
>     <text x="86" y="203">0</text>
>     <text x="301" y="203">N</text>
>     <text x="392" y="203">n</text>
>   </g>
> </svg>

> **Answer #3: Tích chập câu c (Hình BT 1.21b)**
>
> Từ hình vẽ, phương trình toán học của hai tín hiệu là:
>
> $$x_1(n) = \begin{cases} \dfrac{2n}{N-1} - 1 & 0 \le n \le N - 1 \\ 0 & n \text{ còn lại} \end{cases}, \qquad x_2(n) = \begin{cases} 1 - \dfrac{n}{N} & 0 \le n \le N - 1 \\ 0 & n \text{ còn lại} \end{cases}$$
>
> Tích chập chỉ khác $0$ trên $[0, 2N - 2]$, chia làm hai miền:
>
> - **Miền 1 ($0 \le n \le N - 1$):** biến $k$ chạy từ $0$ đến $n$:
>
> $$x_3(n) = \sum_{k=0}^{n} \left(\frac{2k}{N-1} - 1\right)\left(1 - \frac{n-k}{N}\right)$$
>
> Khai triển và áp dụng công thức tổng $\sum 1, \sum k, \sum k^2$:
>
> $$x_3(n) = \frac{(n+1)\left[-2n^2 + (9N - 1)n - 6N(N - 1)\right]}{6N(N - 1)}$$
>
> - **Miền 2 ($N \le n \le 2N - 2$):** biến $k$ chạy từ $n - N + 1$ đến $N - 1$. Đặt $k' = N - 1 - k$ và $m = 2N - 2 - n$:
>
> $$x_3(n) = \sum_{k'=0}^{m} \left(1 - \frac{2k'}{N-1}\right)\frac{m + 1 - k'}{N} = \frac{(2N - 1 - n)(2N - n)(2n - N + 1)}{6N(N - 1)}$$
>
> - Với $n < 0$ hoặc $n > 2N - 2$: $x_3(n) = 0$.

> **Question #4: Tích chập câu d (dãy mũ hữu hạn và dãy mũ trễ)**
>
> Tính $x_3(n) = x_1(n) * x_2(n)$ với $n_0 > 0$ và $0 < \alpha, \beta < 1$:
>
> $$x_1(n) = \begin{cases} \alpha^n & 0 \le n \le N - 1 \\ 0 & n \text{ còn lại} \end{cases}, \qquad x_2(n) = \begin{cases} \beta^{n - n_0} & n \ge n_0 \\ 0 & n < n_0 \end{cases}$$

> **Answer #4: Tích chập câu d (dãy mũ hữu hạn và dãy mũ trễ)**
>
> Theo định nghĩa tích chập:
>
> $$x_3(n) = \sum_{k=0}^{N-1} \alpha^k\,x_2(n-k) = \sum_{k=0}^{\min(N-1,\,n-n_0)} \alpha^k\,\beta^{n - n_0 - k}$$
>
> Xét ba miền giá trị của $n$:
>
> - **Với $n < n_0$:** $x_3(n) = 0$.
> - **Với $n_0 \le n \le n_0 + N - 1$:** $k$ chạy từ $0$ đến $n - n_0$:
>
> $$x_3(n) = \beta^{n - n_0}\sum_{k=0}^{n - n_0} \left(\frac{\alpha}{\beta}\right)^k = \begin{cases} \dfrac{\beta^{n - n_0 + 1} - \alpha^{n - n_0 + 1}}{\beta - \alpha} & \alpha \ne \beta \\ (n - n_0 + 1)\,\alpha^{n - n_0} & \alpha = \beta \end{cases}$$
>
> - **Với $n \ge n_0 + N$:** $k$ chạy từ $0$ đến $N - 1$:
>
> $$x_3(n) = \beta^{n - n_0}\sum_{k=0}^{N - 1} \left(\frac{\alpha}{\beta}\right)^k = \begin{cases} \beta^{n - n_0 - N + 1}\,\dfrac{\beta^N - \alpha^N}{\beta - \alpha} & \alpha \ne \beta \\ N\,\alpha^{n - n_0} & \alpha = \beta \end{cases}$$


### Dạng 4: Phương trình sai phân tuyến tính hệ số hằng

#### Đề bài

**Bài tập 1-22.** Hãy giải phương trình sai phân bậc nhất sau đây với điều kiện đầu $y(-1) = 0$ và $x(n) = u(n)$:

$$y(n) = x(n) + a\,y(n - 1)$$

> **Question #1: Giải bằng phương pháp thế (câu a)**
>
> Giải phương trình $y(n) = x(n) + a\,y(n-1)$ với $y(-1) = 0$, $x(n) = u(n)$ bằng phương pháp thế liên tiếp.

> **Answer #1: Giải bằng phương pháp thế (câu a)**
>
> Tính lần lượt các mẫu đầu với $x(n) = 1$ ($\forall n \ge 0$) và $y(-1) = 0$:
>
> - $y(0) = x(0) + a\,y(-1) = 1$
> - $y(1) = x(1) + a\,y(0) = 1 + a$
> - $y(2) = x(2) + a\,y(1) = 1 + a + a^2$
>
> Quy nạp cho $n \ge 0$:
>
> $$y(n) = \sum_{k=0}^{n} a^k = \begin{cases} \dfrac{1 - a^{n+1}}{1 - a} & a \ne 1 \\ n + 1 & a = 1 \end{cases}$$
>
> (Với $n < 0$: $y(n) = 0$.)

> **Question #2: Giải bằng phương pháp tìm nghiệm tổng quát (câu b)**
>
> Giải phương trình $y(n) = x(n) + a\,y(n-1)$ với $y(-1) = 0$, $x(n) = u(n)$ bằng phương pháp tìm nghiệm thuần nhất cộng nghiệm riêng.

> **Answer #2: Giải bằng phương pháp tìm nghiệm tổng quát (câu b)**
>
> Viết lại phương trình: $y(n) - a\,y(n-1) = u(n)$.
>
> Phương trình đặc trưng: $\lambda - a = 0 \implies \lambda = a$, nên nghiệm thuần nhất có dạng:
>
> $$y_{th}(n) = C\,a^n$$
>
> Vì $x(n) = 1$ với $n \ge 0$:
>
> - **Trường hợp $a \ne 1$:** chọn nghiệm riêng $y_r(n) = D$. Thay vào phương trình: $D - aD = 1 \implies D = \frac{1}{1 - a}$. Nghiệm tổng quát $y(n) = C a^n + \frac{1}{1 - a}$.
>   Từ $y(-1) = 0 \implies y(0) = 1 + a\cdot 0 = 1$, thay $n = 0$: $C + \frac{1}{1 - a} = 1 \implies C = -\frac{a}{1 - a}$. Vậy:
>
> $$y(n) = \left(\frac{1 - a^{n+1}}{1 - a}\right) u(n)$$
>
> - **Trường hợp $a = 1$:** nghiệm riêng trùng nghiệm đặc trưng nên chọn $y_r(n) = Dn$. Thay vào: $Dn - D(n-1) = 1 \implies D = 1$. Nghiệm tổng quát $y(n) = C + n$. Từ $y(0) = 1 \implies C = 1$. Vậy:
>
> $$y(n) = (n + 1)\,u(n)$$

#### Đề bài

**Bài tập 1-23.** Hãy giải phương trình sai phân tuyến tính hệ số hằng sau đây (xét nghiệm với $n \ge 0$):

$$y(n) = x(n) - 3\,y(n - 1)$$

> **Question #1: Câu a ($y(-1) = 0$, $x(n) = n^2 + n$)**
>
> Tìm nghiệm $y(n)$ với $n \ge 0$ khi điều kiện đầu $y(-1) = 0$ và kích thích $x(n) = n^2 + n$.

> **Answer #1: Câu a ($y(-1) = 0$, $x(n) = n^2 + n$)**
>
> Viết lại: $y(n) + 3\,y(n-1) = n^2 + n$.
>
> **1. Nghiệm thuần nhất:** $\lambda + 3 = 0 \implies \lambda = -3$, nên $y_{th}(n) = C(-3)^n$.
>
> **2. Nghiệm riêng:** vế phải là đa thức bậc $2$ nên chọn $y_r(n) = An^2 + Bn + C_0$. Thay vào phương trình:
>
> $$An^2 + Bn + C_0 + 3\left[A(n-1)^2 + B(n-1) + C_0\right] = n^2 + n$$
>
> $$4An^2 + (-6A + 4B)n + (3A - 3B + 4C_0) = n^2 + n$$
>
> Đồng nhất hệ số:
>
> - $4A = 1 \implies A = \frac{1}{4}$
> - $-6\cdot\frac{1}{4} + 4B = 1 \implies 4B = \frac{5}{2} \implies B = \frac{5}{8}$
> - $\frac{3}{4} - \frac{15}{8} + 4C_0 = 0 \implies 4C_0 = \frac{9}{8} \implies C_0 = \frac{9}{32}$
>
> **3. Tìm hằng số $C$:** nghiệm tổng quát $y(n) = C(-3)^n + \frac{1}{4}n^2 + \frac{5}{8}n + \frac{9}{32}$. Tại $n = 0$: $y(0) = x(0) - 3y(-1) = 0 - 0 = 0$.
>
> $$C + \frac{9}{32} = 0 \implies C = -\frac{9}{32}$$
>
> **Kết luận ($n \ge 0$):**
>
> $$y(n) = -\frac{9}{32}(-3)^n + \frac{1}{4}n^2 + \frac{5}{8}n + \frac{9}{32}$$

> **Question #2: Câu b ($y(-1) = 2$, $x(n) = n^2 + n$)**
>
> Tìm nghiệm $y(n)$ với $n \ge 0$ khi điều kiện đầu $y(-1) = 2$ và kích thích $x(n) = n^2 + n$.

> **Answer #2: Câu b ($y(-1) = 2$, $x(n) = n^2 + n$)**
>
> Nghiệm thuần nhất và nghiệm riêng giữ nguyên như câu a:
>
> $$y(n) = C(-3)^n + \frac{1}{4}n^2 + \frac{5}{8}n + \frac{9}{32}$$
>
> Tại $n = 0$: $y(0) = x(0) - 3y(-1) = 0 - 3(2) = -6$. Thay $n = 0$ vào nghiệm tổng quát:
>
> $$C + \frac{9}{32} = -6 \implies C = -\frac{201}{32}$$
>
> **Kết luận ($n \ge 0$):**
>
> $$y(n) = -\frac{201}{32}(-3)^n + \frac{1}{4}n^2 + \frac{5}{8}n + \frac{9}{32}$$

> **Question #3: Câu c ($y(-1) = 2$, $x(n) = u(n)$)**
>
> Tìm nghiệm $y(n)$ với $n \ge 0$ khi điều kiện đầu $y(-1) = 2$ và kích thích $x(n) = u(n)$.

> **Answer #3: Câu c ($y(-1) = 2$, $x(n) = u(n)$)**
>
> Với $n \ge 0$, phương trình là $y(n) + 3\,y(n-1) = 1$.
>
> - Nghiệm thuần nhất: $y_{th}(n) = C(-3)^n$.
> - Nghiệm riêng: chọn $y_r(n) = D \implies D + 3D = 1 \implies D = \frac{1}{4}$.
> - Nghiệm tổng quát: $y(n) = C(-3)^n + \frac{1}{4}$.
> - Điều kiện tại $n = 0$: $y(0) = u(0) - 3y(-1) = 1 - 6 = -5$.
>
> $$C + \frac{1}{4} = -5 \implies C = -\frac{21}{4}$$
>
> **Kết luận ($n \ge 0$):**
>
> $$y(n) = -\frac{21}{4}(-3)^n + \frac{1}{4}$$

#### Đề bài

**Bài tập 1-24.** Hãy giải phương trình sai phân tuyến tính hệ số hằng sau đây với điều kiện đầu $y(-1) = y(-2) = 0$ và $x(n) = (-1)^n u(n)$:

$$y(n) - 3\,y(n-1) + 5\,y(n-2) = x(n) - x(n-1)$$

> **Question #1: Giải phương trình sai phân bậc hai có nghiệm đặc trưng phức**
>
> Tìm biểu thức tường minh của $y(n)$ với $n \ge 0$ cho phương trình sai phân đã cho.

> **Answer #1: Giải phương trình sai phân bậc hai có nghiệm đặc trưng phức**
>
> **1. Nghiệm thuần nhất:** phương trình đặc trưng:
>
> $$\lambda^2 - 3\lambda + 5 = 0 \implies \lambda_{1,2} = \frac{3 \pm j\sqrt{11}}{2} = \sqrt{5}\,e^{\pm j\theta}$$
>
> với $\cos\theta = \frac{3}{2\sqrt{5}}$, $\sin\theta = \frac{\sqrt{11}}{2\sqrt{5}}$, tức $\theta = \arctan\frac{\sqrt{11}}{3}$. Do đó:
>
> $$y_{th}(n) = 5^{n/2}\left[C_1\cos(n\theta) + C_2\sin(n\theta)\right]$$
>
> **2. Nghiệm riêng ($n \ge 1$):** vế phải là $x(n) - x(n-1) = (-1)^n - (-1)^{n-1} = 2(-1)^n$. Chọn $y_r(n) = D(-1)^n$, thay vào phương trình:
>
> $$D(1 + 3 + 5)(-1)^n = 2(-1)^n \implies D = \frac{2}{9}$$
>
> **3. Điều kiện ban đầu:** tính trực tiếp từ phương trình sai phân (với $y(-1) = y(-2) = 0$, $x(-1) = 0$):
>
> - $y(0) = x(0) = 1$
> - $y(1) = 3y(0) - 5y(-1) + x(1) - x(0) = 3 - 1 - 1 = 1$
> - $y(2) = 3y(1) - 5y(0) + x(2) - x(1) = 3 - 5 + 1 - (-1) = 0$
>
> Áp dụng dạng nghiệm $y(n) = 5^{n/2}[C_1\cos(n\theta) + C_2\sin(n\theta)] + \frac{2}{9}(-1)^n$ tại $n = 1$ và $n = 2$ (với $\cos 2\theta = -\frac{1}{10}$, $\sin 2\theta = \frac{3\sqrt{11}}{10}$):
>
> - $n = 1$: $\frac{3}{2}C_1 + \frac{\sqrt{11}}{2}C_2 = \frac{11}{9}$
> - $n = 2$: $-\frac{1}{2}C_1 + \frac{3\sqrt{11}}{2}C_2 = -\frac{2}{9}$
>
> Giải hệ được $C_1 = \frac{7}{9}$ và $C_2 = \frac{1}{9\sqrt{11}}$. Kiểm tra tại $n = 0$: $C_1 + \frac{2}{9} = \frac{7}{9} + \frac{2}{9} = 1 = y(0)$ (đúng cho mọi $n \ge 0$).
>
> **Kết luận:**
>
> $$y(n) = \left[5^{n/2}\left(\frac{7}{9}\cos(n\theta) + \frac{1}{9\sqrt{11}}\sin(n\theta)\right) + \frac{2}{9}(-1)^n\right] u(n), \quad \theta = \arctan\frac{\sqrt{11}}{3}$$

#### Đề bài

**Bài tập 1-25.** Hãy tìm đáp ứng xung $h(n)$ của hệ thống nhân quả được mô tả bởi phương trình sai phân sau đây:

$$y(n) - 4\,y(n-1) + 4\,y(n-2) = x(n) - x(n-1)$$

> **Question #1: Tìm đáp ứng xung $h(n)$ của hệ bậc hai có nghiệm đặc trưng kép**
>
> Tìm đáp ứng xung $h(n)$ (với điều kiện hệ nhân quả: $h(-1) = h(-2) = 0$) của hệ thống đã cho.

> **Answer #1: Tìm đáp ứng xung $h(n)$ của hệ bậc hai có nghiệm đặc trưng kép**
>
> Đặt $x(n) = \delta(n)$ và $y(n) = h(n)$:
>
> $$h(n) - 4\,h(n-1) + 4\,h(n-2) = \delta(n) - \delta(n-1)$$
>
> **1. Phương trình đặc trưng:**
>
> $$\lambda^2 - 4\lambda + 4 = (\lambda - 2)^2 = 0 \implies \lambda_1 = \lambda_2 = 2 \text{ (nghiệm kép)}$$
>
> **2. Dạng nghiệm tổng quát:** vì vế phải bằng $0$ với mọi $n \ge 2$, ta có:
>
> $$h(n) = (C_1 + C_2 n)\,2^n$$
>
> **3. Tính các mẫu đầu:**
>
> - $h(0) = 4h(-1) - 4h(-2) + \delta(0) - \delta(-1) = 1$
> - $h(1) = 4h(0) - 4h(-1) + \delta(1) - \delta(0) = 4 - 1 = 3$
> - $h(2) = 4h(1) - 4h(0) + 0 = 12 - 4 = 8$
>
> Thay $n = 0$ và $n = 1$ vào $(C_1 + C_2 n)2^n$:
>
> - $n = 0$: $C_1 = 1$
> - $n = 1$: $(1 + C_2)\cdot 2 = 3 \implies C_2 = \frac{1}{2}$
>
> Kiểm tra $n = 2$: $(1 + 1)\cdot 4 = 8 = h(2)$ (khớp!).
>
> **Kết luận:**
>
> $$h(n) = \left(1 + \frac{n}{2}\right) 2^n\,u(n)$$

#### Đề bài

**Bài tập 1-26.** Hãy giải phương trình sai phân tuyến tính hệ số hằng sau đây với kích thích $x(n) = 4^n u(n)$:

$$y(n) - 3\,y(n-1) - 4\,y(n-2) = x(n) + 2\,x(n-1)$$

> **Question #1: Câu a ($y(-1) = y(-2) = 0$)**
>
> Tìm nghiệm $y(n)$ ($n \ge 0$) với điều kiện đầu $y(-1) = y(-2) = 0$ và $x(n) = 4^n u(n)$.

> **Answer #1: Câu a ($y(-1) = y(-2) = 0$)**
>
> **1. Nghiệm thuần nhất:** phương trình đặc trưng:
>
> $$\lambda^2 - 3\lambda - 4 = (\lambda - 4)(\lambda + 1) = 0 \implies \lambda_1 = 4, \quad \lambda_2 = -1$$
>
> Do đó $y_{th}(n) = C_1 4^n + C_2 (-1)^n$.
>
> **2. Nghiệm riêng ($n \ge 1$):** vế phải là $4^n + 2\cdot 4^{n-1} = \frac{3}{2}\cdot 4^n$. Vì cơ số $4$ trùng với nghiệm đặc trưng $\lambda_1 = 4$, ta chọn $y_r(n) = D\,n\,4^n$. Thay vào phương trình:
>
> $$D\,4^n\left[n - \frac{3}{4}(n-1) - \frac{1}{4}(n-2)\right] = \frac{3}{2}\cdot 4^n \implies \frac{5}{4}D = \frac{3}{2} \implies D = \frac{6}{5}$$
>
> **3. Tìm $C_1, C_2$:** tính trực tiếp:
>
> - $y(0) = x(0) + 2x(-1) = 1$
> - $y(1) = 3y(0) + 4y(-1) + x(1) + 2x(0) = 3 + 0 + 4 + 2 = 9$
>
> Thay $n = 0$ và $n = 1$ vào $y(n) = C_1 4^n + C_2 (-1)^n + \frac{6}{5}n\,4^n$:
>
> - $n = 0$: $C_1 + C_2 = 1$
> - $n = 1$: $4C_1 - C_2 + \frac{24}{5} = 9 \implies 4C_1 - C_2 = \frac{21}{5}$
>
> Cộng hai phương trình: $5C_1 = \frac{26}{5} \implies C_1 = \frac{26}{25}$, suy ra $C_2 = -\frac{1}{25}$. (Kiểm tra $n = 2$: $y(2) = 55$, khớp công thức.)
>
> **Kết luận:**
>
> $$y(n) = \left[\left(\frac{26}{25} + \frac{6}{5}n\right) 4^n - \frac{1}{25}(-1)^n\right] u(n)$$

> **Question #2: Câu b ($y(-1) = 1$, $y(-2) = 3$)**
>
> Tìm nghiệm $y(n)$ ($n \ge 0$) với điều kiện đầu $y(-1) = 1$, $y(-2) = 3$ và $x(n) = 4^n u(n)$.

> **Answer #2: Câu b ($y(-1) = 1$, $y(-2) = 3$)**
>
> Nghiệm thuần nhất và nghiệm riêng giữ nguyên như câu a:
>
> $$y(n) = C_1 4^n + C_2 (-1)^n + \frac{6}{5}n\,4^n$$
>
> Tính trực tiếp hai mẫu đầu với $y(-1) = 1$, $y(-2) = 3$, $x(-1) = 0$:
>
> - $y(0) = 3y(-1) + 4y(-2) + x(0) = 3 + 12 + 1 = 16$
> - $y(1) = 3y(0) + 4y(-1) + x(1) + 2x(0) = 48 + 4 + 4 + 2 = 58$
>
> Thay $n = 0$ và $n = 1$:
>
> - $n = 0$: $C_1 + C_2 = 16$
> - $n = 1$: $4C_1 - C_2 = 58 - \frac{24}{5} = \frac{266}{5}$
>
> Cộng hai phương trình: $5C_1 = \frac{346}{5} \implies C_1 = \frac{346}{25}$, suy ra $C_2 = 16 - \frac{346}{25} = \frac{54}{25}$.
>
> **Kết luận:**
>
> $$y(n) = \left[\left(\frac{346}{25} + \frac{6}{5}n\right) 4^n + \frac{54}{25}(-1)^n\right] u(n)$$


### Dạng 5: Sơ đồ khối và sơ đồ thực hiện hệ thống LTI

#### Đề bài

**Bài tập 1-27.** Hãy tìm đáp ứng xung $h(n)$ của hệ thống tuyến tính bất biến có sơ đồ trên Hình BT 1-27 dưới đây:

<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 540 135" width="540" height="135">
  <g stroke="currentColor" fill="none" stroke-width="1.5">
    <line x1="15" y1="68" x2="55" y2="68"/>
    <polygon points="55,68 47,64 47,72" fill="currentColor" stroke="none"/>
    <rect x="55" y="52" width="58" height="32"/>
    <line x1="113" y1="68" x2="145" y2="68"/>
    <rect x="145" y="52" width="58" height="32"/>
    <line x1="203" y1="68" x2="232" y2="68"/>
    <line x1="232" y1="34" x2="232" y2="104"/>
    <line x1="232" y1="34" x2="262" y2="34"/>
    <rect x="262" y="18" width="58" height="32"/>
    <line x1="320" y1="34" x2="352" y2="34"/>
    <rect x="352" y="18" width="58" height="32"/>
    <line x1="410" y1="34" x2="452" y2="34"/>
    <line x1="452" y1="34" x2="452" y2="55"/>
    <line x1="232" y1="104" x2="307" y2="104"/>
    <rect x="307" y="88" width="58" height="32"/>
    <line x1="365" y1="104" x2="452" y2="104"/>
    <line x1="452" y1="104" x2="452" y2="81"/>
    <circle cx="452" cy="68" r="13"/>
    <line x1="465" y1="68" x2="520" y2="68"/>
    <polygon points="520,68 512,64 512,72" fill="currentColor" stroke="none"/>
  </g>
  <g fill="currentColor" font-family="sans-serif" font-size="12" text-anchor="middle">
    <text x="84" y="72">h₁(n)</text>
    <text x="174" y="72">h₂(n)</text>
    <text x="291" y="38">h₃(n)</text>
    <text x="381" y="38">h₄(n)</text>
    <text x="336" y="108">h₅(n)</text>
    <text x="452" y="73" font-size="16">+</text>
  </g>
</svg>

Với các đáp ứng xung thành phần:

- $h_1(n) = \delta(n - 4)$
- $h_2(n) = \text{rect}_4(n + 4)$
- $h_3(n) = \delta(n + 2)$
- $h_4(n) = \dfrac{1}{2}\text{rect}_3(n - 3)$
- $h_5(n) = \dfrac{1}{2}\text{rect}_3(n - 1)$

> **Question #1: Đáp ứng xung $h(n)$ của sơ đồ Hình BT 1-27**
>
> Rút gọn sơ đồ khối và tính đáp ứng xung tổng quát $h(n)$ của hệ thống trên Hình BT 1-27.

> **Answer #1: Đáp ứng xung $h(n)$ của sơ đồ Hình BT 1-27**
>
> Từ sơ đồ ta có biểu thức đáp ứng xung tương đương:
>
> $$h(n) = h_1(n) * h_2(n) * \left[h_3(n) * h_4(n) + h_5(n)\right]$$
>
> Tính từng cụm:
>
> - $h_1(n) * h_2(n) = \delta(n - 4) * \text{rect}_4(n + 4) = \text{rect}_4(n)$ (bằng $1$ trên $[0, 3]$).
> - $h_3(n) * h_4(n) = \delta(n + 2) * \frac{1}{2}\text{rect}_3(n - 3) = \frac{1}{2}\text{rect}_3(n - 1)$.
> - $h_3(n) * h_4(n) + h_5(n) = \frac{1}{2}\text{rect}_3(n - 1) + \frac{1}{2}\text{rect}_3(n - 1) = \text{rect}_3(n - 1)$ (bằng $1$ trên $[1, 3]$).
>
> Vậy:
>
> $$h(n) = \text{rect}_4(n) * \text{rect}_3(n - 1)$$
>
> Dãy khác $0$ trên $[0 + 1, 3 + 3] = [1, 6]$:
>
> | $n$ | $1$ | $2$ | $3$ | $4$ | $5$ | $6$ |
> |---|---|---|---|---|---|---|
> | $h(n)$ | $1$ | $2$ | $3$ | $3$ | $2$ | $1$ |
>
> Kết luận: $h(n) = \{1, 2, 3, 3, 2, 1\}$ tại $n = 1, 2, 3, 4, 5, 6$ (và bằng $0$ với $n$ còn lại).

#### Đề bài

**Bài tập 1-28.** Hãy tìm đáp ứng xung $h(n)$ của hệ thống tuyến tính bất biến có sơ đồ trên Hình BT 1-28 dưới đây:

<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 540 215" width="540" height="215">
  <g stroke="currentColor" fill="none" stroke-width="1.5">
    <line x1="15" y1="112" x2="88" y2="112"/>
    <polygon points="88,112 80,108 80,116" fill="currentColor" stroke="none"/>
    <line x1="88" y1="32" x2="88" y2="188"/>
    <line x1="88" y1="32" x2="128" y2="32"/>
    <rect x="128" y="16" width="58" height="32"/>
    <line x1="186" y1="32" x2="228" y2="32"/>
    <rect x="228" y="16" width="58" height="32"/>
    <line x1="286" y1="32" x2="352" y2="32"/>
    <line x1="352" y1="32" x2="352" y2="99"/>
    <line x1="88" y1="112" x2="138" y2="112"/>
    <line x1="138" y1="82" x2="138" y2="142"/>
    <line x1="138" y1="82" x2="178" y2="82"/>
    <rect x="178" y="66" width="58" height="32"/>
    <line x1="236" y1="82" x2="282" y2="82"/>
    <line x1="282" y1="82" x2="282" y2="99"/>
    <line x1="138" y1="142" x2="178" y2="142"/>
    <rect x="178" y="126" width="58" height="32"/>
    <line x1="236" y1="142" x2="282" y2="142"/>
    <line x1="282" y1="142" x2="282" y2="125"/>
    <circle cx="282" cy="112" r="13"/>
    <line x1="295" y1="112" x2="339" y2="112"/>
    <line x1="88" y1="188" x2="178" y2="188"/>
    <rect x="178" y="172" width="58" height="32"/>
    <line x1="236" y1="188" x2="352" y2="188"/>
    <line x1="352" y1="188" x2="352" y2="125"/>
    <circle cx="352" cy="112" r="13"/>
    <line x1="365" y1="112" x2="405" y2="112"/>
    <rect x="405" y="96" width="58" height="32"/>
    <line x1="463" y1="112" x2="520" y2="112"/>
    <polygon points="520,112 512,108 512,116" fill="currentColor" stroke="none"/>
  </g>
  <g fill="currentColor" font-family="sans-serif" font-size="12" text-anchor="middle">
    <text x="44" y="130">x(n)</text>
    <text x="157" y="36">h₁(n)</text>
    <text x="257" y="36">h₂(n)</text>
    <text x="207" y="86">h₃(n)</text>
    <text x="207" y="146">h₄(n)</text>
    <text x="207" y="192">h₅(n)</text>
    <text x="282" y="117" font-size="16">+</text>
    <text x="352" y="117" font-size="16">+</text>
    <text x="434" y="116">h₆(n)</text>
    <text x="492" y="130">y(n)</text>
  </g>
</svg>

Với:

- $h_1(n) = \delta(n + 1)$, $h_2(n) = \text{rect}_3(n - 1)$
- $h_3(n) = \delta(n + 1)$, $h_4(n) = \delta(n)$
- $h_5(n) = u(n - 2) - u(n - 5)$, $h_6(n) = \delta(n - 2)$

> **Question #1: Đáp ứng xung $h(n)$ của sơ đồ Hình BT 1-28**
>
> Rút gọn sơ đồ khối và tính đáp ứng xung tổng quát $h(n)$ của hệ thống trên Hình BT 1-28.

> **Answer #1: Đáp ứng xung $h(n)$ của sơ đồ Hình BT 1-28**
>
> Từ sơ đồ ta có:
>
> $$h(n) = \left[h_1(n) * h_2(n) + h_3(n) + h_4(n) + h_5(n)\right] * h_6(n)$$
>
> Tính từng thành phần bên trong ngoặc:
>
> - $h_1(n) * h_2(n) = \delta(n + 1) * \text{rect}_3(n - 1) = \text{rect}_3(n)$ (bằng $1$ trên $[0, 2]$).
> - $h_3(n) = \delta(n + 1)$ (bằng $1$ tại $n = -1$).
> - $h_4(n) = \delta(n)$ (bằng $1$ tại $n = 0$).
> - $h_5(n) = u(n - 2) - u(n - 5) = \text{rect}_3(n - 2)$ (bằng $1$ trên $[2, 4]$).
>
> Cộng bốn dãy lại (gọi là $g(n)$):
>
> | $n$ | $-1$ | $0$ | $1$ | $2$ | $3$ | $4$ |
> |---|---|---|---|---|---|---|
> | $h_1 * h_2$ | $0$ | $1$ | $1$ | $1$ | $0$ | $0$ |
> | $h_3$ | $1$ | $0$ | $0$ | $0$ | $0$ | $0$ |
> | $h_4$ | $0$ | $1$ | $0$ | $0$ | $0$ | $0$ |
> | $h_5$ | $0$ | $0$ | $0$ | $1$ | $1$ | $1$ |
> | $g(n)$ | $1$ | $2$ | $1$ | $2$ | $1$ | $1$ |
>
> Cuối cùng chập với $h_6(n) = \delta(n - 2)$ (dịch phải $2$ mẫu):
>
> $$h(n) = g(n - 2) = \{1, 2, 1, 2, 1, 1\} \text{ tại } n = 1, 2, 3, 4, 5, 6$$
>
> (và bằng $0$ với các $n$ còn lại).

#### Đề bài

**Bài tập 1-29.** Hãy tìm đáp ứng xung $h(n)$ của hệ thống tuyến tính bất biến có sơ đồ trên Hình BT 1-29 dưới đây:

<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 540 135" width="540" height="135">
  <g stroke="currentColor" fill="none" stroke-width="1.5">
    <line x1="15" y1="68" x2="72" y2="68"/>
    <polygon points="72,68 64,64 64,72" fill="currentColor" stroke="none"/>
    <line x1="72" y1="32" x2="72" y2="104"/>
    <line x1="72" y1="32" x2="112" y2="32"/>
    <rect x="112" y="16" width="58" height="32"/>
    <line x1="170" y1="32" x2="215" y2="32"/>
    <line x1="215" y1="32" x2="215" y2="55"/>
    <line x1="72" y1="104" x2="112" y2="104"/>
    <rect x="112" y="88" width="58" height="32"/>
    <line x1="170" y1="104" x2="215" y2="104"/>
    <line x1="215" y1="104" x2="215" y2="81"/>
    <circle cx="215" cy="68" r="13"/>
    <line x1="228" y1="68" x2="275" y2="68"/>
    <line x1="275" y1="32" x2="275" y2="104"/>
    <line x1="275" y1="32" x2="315" y2="32"/>
    <rect x="315" y="16" width="58" height="32"/>
    <line x1="373" y1="32" x2="418" y2="32"/>
    <line x1="418" y1="32" x2="418" y2="55"/>
    <line x1="275" y1="104" x2="315" y2="104"/>
    <rect x="315" y="88" width="58" height="32"/>
    <line x1="373" y1="104" x2="418" y2="104"/>
    <line x1="418" y1="104" x2="418" y2="81"/>
    <circle cx="418" cy="68" r="13"/>
    <line x1="431" y1="68" x2="520" y2="68"/>
    <polygon points="520,68 512,64 512,72" fill="currentColor" stroke="none"/>
  </g>
  <g fill="currentColor" font-family="sans-serif" font-size="12" text-anchor="middle">
    <text x="40" y="86">x(n)</text>
    <text x="141" y="36">h₁(n)</text>
    <text x="141" y="108">h₂(n)</text>
    <text x="215" y="73" font-size="16">+</text>
    <text x="344" y="36">h₃(n)</text>
    <text x="344" y="108">h₄(n)</text>
    <text x="418" y="73" font-size="16">+</text>
    <text x="480" y="86">y(n)</text>
  </g>
</svg>

Với:

- $h_1(n) = \delta(n) + \delta(n - 1) + \delta(n - 2)$
- $h_2(n) = \dfrac{1}{2}\text{rect}_2(n - 1)$
- $h_3(n) = n + 1$ ($0 \le n \le 4$), $= 0$ với $n$ còn lại
- $h_4(n) = 5 - \dfrac{n}{4}$ ($0 \le n \le 4$), $= 0$ với $n$ còn lại

> **Question #1: Đáp ứng xung $h(n)$ của sơ đồ Hình BT 1-29**
>
> Rút gọn sơ đồ khối và tính đáp ứng xung tổng quát $h(n)$ của hệ thống trên Hình BT 1-29.

> **Answer #1: Đáp ứng xung $h(n)$ của sơ đồ Hình BT 1-29**
>
> Sơ đồ gồm hai cụm song song ghép nối tiếp:
>
> $$h(n) = \underbrace{[h_1(n) + h_2(n)]}_{s_1(n)} * \underbrace{[h_3(n) + h_4(n)]}_{s_2(n)}$$
>
> Tính từng cụm:
>
> - $s_1(n) = h_1(n) + h_2(n) = \delta(n) + \frac{3}{2}\delta(n-1) + \frac{3}{2}\delta(n-2) = \left\{1, \frac{3}{2}, \frac{3}{2}\right\}$ tại $n = 0, 1, 2$.
> - $s_2(n) = h_3(n) + h_4(n) = (n + 1) + \left(5 - \frac{n}{4}\right) = 6 + \frac{3}{4}n$ trên $0 \le n \le 4$:
>
> $$s_2(n) = \left\{6, \frac{27}{4}, \frac{15}{2}, \frac{33}{4}, 9\right\} \text{ tại } n = 0, 1, 2, 3, 4$$
>
> Tính tích chập $h(n) = s_2(n) + \frac{3}{2}s_2(n-1) + \frac{3}{2}s_2(n-2)$ trên $[0, 6]$:
>
> | $n$ | $0$ | $1$ | $2$ | $3$ | $4$ | $5$ | $6$ |
> |---|---|---|---|---|---|---|---|
> | $s_2(n)$ | $6$ | $\frac{27}{4}$ | $\frac{15}{2}$ | $\frac{33}{4}$ | $9$ | $0$ | $0$ |
> | $\frac{3}{2}s_2(n-1)$ | $0$ | $9$ | $\frac{81}{8}$ | $\frac{45}{4}$ | $\frac{99}{8}$ | $\frac{27}{2}$ | $0$ |
> | $\frac{3}{2}s_2(n-2)$ | $0$ | $0$ | $9$ | $\frac{81}{8}$ | $\frac{45}{4}$ | $\frac{99}{8}$ | $\frac{27}{2}$ |
> | $h(n)$ | $6$ | $\frac{63}{4}$ | $\frac{213}{8}$ | $\frac{237}{8}$ | $\frac{261}{8}$ | $\frac{207}{8}$ | $\frac{27}{2}$ |
>
> Vậy $h(n) = \left\{6, \frac{63}{4}, \frac{213}{8}, \frac{237}{8}, \frac{261}{8}, \frac{207}{8}, \frac{27}{2}\right\}$ tại $n = 0 \dots 6$ (và bằng $0$ với $n$ còn lại).

#### Đề bài

**Bài tập 1-30.** Hãy tìm đáp ứng xung $h(n)$ của hệ thống tuyến tính bất biến có sơ đồ trên Hình BT 1-30 dưới đây:

<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 500 175" width="500" height="175">
  <g stroke="currentColor" fill="none" stroke-width="1.5">
    <line x1="15" y1="98" x2="72" y2="98"/>
    <polygon points="72,98 64,94 64,102" fill="currentColor" stroke="none"/>
    <line x1="72" y1="54" x2="72" y2="144"/>
    <line x1="72" y1="54" x2="112" y2="54"/>
    <line x1="112" y1="28" x2="112" y2="80"/>
    <line x1="112" y1="28" x2="152" y2="28"/>
    <rect x="152" y="12" width="58" height="32"/>
    <line x1="210" y1="28" x2="255" y2="28"/>
    <line x1="255" y1="28" x2="255" y2="41"/>
    <line x1="112" y1="80" x2="152" y2="80"/>
    <rect x="152" y="64" width="58" height="32"/>
    <line x1="210" y1="80" x2="255" y2="80"/>
    <line x1="255" y1="80" x2="255" y2="67"/>
    <circle cx="255" cy="54" r="13"/>
    <line x1="268" y1="54" x2="365" y2="54"/>
    <line x1="365" y1="54" x2="365" y2="85"/>
    <line x1="72" y1="144" x2="132" y2="144"/>
    <rect x="132" y="128" width="58" height="32"/>
    <line x1="190" y1="144" x2="228" y2="144"/>
    <rect x="228" y="128" width="58" height="32"/>
    <line x1="286" y1="144" x2="365" y2="144"/>
    <line x1="365" y1="144" x2="365" y2="111"/>
    <circle cx="365" cy="98" r="13"/>
    <line x1="378" y1="98" x2="480" y2="98"/>
    <polygon points="480,98 472,94 472,102" fill="currentColor" stroke="none"/>
  </g>
  <g fill="currentColor" font-family="sans-serif" font-size="12" text-anchor="middle">
    <text x="40" y="116">x(n)</text>
    <text x="181" y="32">h₁(n)</text>
    <text x="181" y="84">h₂(n)</text>
    <text x="255" y="59" font-size="16">+</text>
    <text x="161" y="148">h₃(n)</text>
    <text x="257" y="148">h₄(n)</text>
    <text x="365" y="103" font-size="16">+</text>
    <text x="435" y="116">y(n)</text>
  </g>
</svg>

Với:

- $h_1(n) = \dfrac{1}{2}\delta(n - 1) + \dfrac{1}{2}\delta(n - 2)$
- $h_2(n) = \dfrac{1}{2}\text{rect}_2(n - 1)$
- $h_3(n) = \delta(n - 3)$
- $h_4(n) = \text{rect}_7(n - 3)$ *(lưu ý lỗi in trong sách: dòng thứ tư bị in lặp là $h_3(n)$ thay vì $h_4(n)$)*

> **Question #1: Đáp ứng xung $h(n)$ của sơ đồ Hình BT 1-30**
>
> Rút gọn sơ đồ khối và tính đáp ứng xung tổng quát $h(n)$ của hệ thống trên Hình BT 1-30.

> **Answer #1: Đáp ứng xung $h(n)$ của sơ đồ Hình BT 1-30**
>
> Từ sơ đồ ta có:
>
> $$h(n) = h_1(n) + h_2(n) + h_3(n) * h_4(n)$$
>
> Tính từng nhánh:
>
> - Nhánh trên: nhận xét $h_1(n) = \frac{1}{2}[\delta(n-1) + \delta(n-2)] = \frac{1}{2}\text{rect}_2(n-1) = h_2(n)$, do đó:
>
> $$h_1(n) + h_2(n) = \text{rect}_2(n - 1) = \begin{cases} 1 & n = 1, 2 \\ 0 & n \text{ còn lại} \end{cases}$$
>
> - Nhánh dưới: $h_3(n) * h_4(n) = \delta(n - 3) * \text{rect}_7(n - 3) = \text{rect}_7(n - 6)$, bằng $1$ trên $6 \le n \le 12$ và bằng $0$ với $n$ còn lại.
>
> Vì hai đoạn $[1, 2]$ và $[6, 12]$ hoàn toàn rời nhau nên:
>
> $$h(n) = \text{rect}_2(n - 1) + \text{rect}_7(n - 6) = \begin{cases} 1 & n \in \{1, 2\} \cup \{6, 7, 8, 9, 10, 11, 12\} \\ 0 & n \text{ còn lại} \end{cases}$$

#### Đề bài

**Bài tập 1-31.** Hãy tìm đáp ứng xung $h(n)$ của hệ thống tuyến tính bất biến có sơ đồ cho trên Hình BT 1-31a và 1-31b.

> **Question #1: Đáp ứng xung $h(n)$ của sơ đồ Hình BT 1-31a**
>
> Tìm phương trình sai phân và đáp ứng xung $h(n)$ của hệ thống trên Hình BT 1-31a:
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 380 185" width="380" height="185">
>   <g stroke="currentColor" fill="none" stroke-width="1.5">
>     <line x1="20" y1="36" x2="178" y2="36"/>
>     <polygon points="178,36 196,26 196,46" transform="rotate(180 187 36)" fill="none"/>
>     <line x1="196" y1="36" x2="262" y2="36"/>
>     <circle cx="275" cy="36" r="13"/>
>     <line x1="288" y1="36" x2="360" y2="36"/>
>     <polygon points="360,36 352,32 352,40" fill="currentColor" stroke="none"/>
>     <line x1="95" y1="36" x2="95" y2="62"/>
>     <rect x="78" y="62" width="34" height="28"/>
>     <line x1="95" y1="90" x2="95" y2="114"/>
>     <rect x="78" y="114" width="34" height="28"/>
>     <line x1="95" y1="142" x2="95" y2="162"/>
>     <line x1="95" y1="100" x2="178" y2="100"/>
>     <polygon points="178,90 178,110 196,100"/>
>     <line x1="196" y1="100" x2="262" y2="100"/>
>     <circle cx="275" cy="100" r="13"/>
>     <line x1="275" y1="87" x2="275" y2="49"/>
>     <polygon points="275,49 271,57 279,57" fill="currentColor" stroke="none"/>
>     <line x1="95" y1="162" x2="178" y2="162"/>
>     <polygon points="178,152 178,172 196,162"/>
>     <line x1="196" y1="162" x2="275" y2="162"/>
>     <line x1="275" y1="162" x2="275" y2="113"/>
>     <polygon points="275,113 271,121 279,121" fill="currentColor" stroke="none"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="12" text-anchor="middle">
>     <text x="48" y="54">x(n)</text>
>     <text x="328" y="54">y(n)</text>
>     <text x="95" y="80">D</text>
>     <text x="95" y="132">D</text>
>     <text x="187" y="21">b₀</text>
>     <text x="187" y="85">b₁</text>
>     <text x="187" y="147">b₂</text>
>     <text x="275" y="41" font-size="16">+</text>
>     <text x="275" y="105" font-size="16">+</text>
>   </g>
> </svg>

> **Answer #1: Đáp ứng xung $h(n)$ của sơ đồ Hình BT 1-31a**
>
> Đây là cấu trúc **dạng trực tiếp** của hệ không đệ quy (FIR) bậc $2$. Đọc tín hiệu tại các điểm nút:
>
> - Tín hiệu nhánh trên cùng: $b_0 x(n)$.
> - Sau bộ trễ $D$ thứ nhất: $x(n-1)$, sau bộ nhân là $b_1 x(n-1)$.
> - Sau bộ trễ $D$ thứ hai: $x(n-2)$, sau bộ nhân là $b_2 x(n-2)$.
>
> Phương trình sai phân:
>
> $$y(n) = b_0 x(n) + b_1 x(n-1) + b_2 x(n-2)$$
>
> Thay $x(n) = \delta(n)$ ta thu được đáp ứng xung:
>
> $$h(n) = b_0\delta(n) + b_1\delta(n-1) + b_2\delta(n-2)$$

> **Question #2: Đáp ứng xung $h(n)$ của sơ đồ Hình BT 1-31b**
>
> Tìm phương trình sai phân và đáp ứng xung $h(n)$ của hệ thống trên Hình BT 1-31b:
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 380 185" width="380" height="185">
>   <g stroke="currentColor" fill="none" stroke-width="1.5">
>     <line x1="20" y1="36" x2="178" y2="36"/>
>     <polygon points="178,26 178,46 196,36"/>
>     <line x1="196" y1="36" x2="262" y2="36"/>
>     <circle cx="275" cy="36" r="13"/>
>     <line x1="288" y1="36" x2="360" y2="36"/>
>     <polygon points="360,36 352,32 352,40" fill="currentColor" stroke="none"/>
>     <line x1="95" y1="36" x2="95" y2="162"/>
>     <line x1="95" y1="100" x2="178" y2="100"/>
>     <polygon points="178,90 178,110 196,100"/>
>     <line x1="196" y1="100" x2="262" y2="100"/>
>     <circle cx="275" cy="100" r="13"/>
>     <rect x="258" y="56" width="34" height="24"/>
>     <line x1="275" y1="87" x2="275" y2="80"/>
>     <line x1="275" y1="56" x2="275" y2="49"/>
>     <polygon points="275,49 271,56 279,56" fill="currentColor" stroke="none"/>
>     <line x1="95" y1="162" x2="178" y2="162"/>
>     <polygon points="178,152 178,172 196,162"/>
>     <line x1="196" y1="162" x2="275" y2="162"/>
>     <rect x="258" y="122" width="34" height="24"/>
>     <line x1="275" y1="162" x2="275" y2="146"/>
>     <line x1="275" y1="122" x2="275" y2="113"/>
>     <polygon points="275,113 271,120 279,120" fill="currentColor" stroke="none"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="12" text-anchor="middle">
>     <text x="48" y="54">x(n)</text>
>     <text x="328" y="54">y(n)</text>
>     <text x="275" y="72">D</text>
>     <text x="275" y="138">D</text>
>     <text x="187" y="21">b₀</text>
>     <text x="187" y="85">b₁</text>
>     <text x="187" y="147">b₂</text>
>     <text x="275" y="41" font-size="16">+</text>
>     <text x="275" y="105" font-size="16">+</text>
>   </g>
> </svg>

> **Answer #2: Đáp ứng xung $h(n)$ của sơ đồ Hình BT 1-31b**
>
> Đây là cấu trúc **dạng chuyển vị** (transposed) của cùng bộ lọc FIR bậc $2$. Truy tín hiệu từ dưới lên:
>
> - Ra khỏi bộ trễ $D$ dưới cùng: $b_2 x(n-1)$.
> - Ra khỏi bộ cộng dưới: $b_1 x(n) + b_2 x(n-1)$.
> - Ra khỏi bộ trễ $D$ trên: $b_1 x(n-1) + b_2 x(n-2)$.
> - Ra khỏi bộ cộng trên (đầu ra $y(n)$):
>
> $$y(n) = b_0 x(n) + b_1 x(n-1) + b_2 x(n-2)$$
>
> Vậy đáp ứng xung vẫn giống hệt câu a:
>
> $$h(n) = b_0\delta(n) + b_1\delta(n-1) + b_2\delta(n-2)$$

#### Đề bài

**Bài tập 1-32.** Hãy tìm đáp ứng xung $h(n)$ của các hệ thống được cho bởi sơ đồ trên Hình BT 1-32a, b, c.

> **Question #1: Đáp ứng xung $h(n)$ của sơ đồ Hình BT 1-32a**
>
> Tìm đáp ứng xung $h(n)$ của hệ thống ghép nối tiếp trên Hình BT 1-32a:
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 460 115" width="460" height="115">
>   <g stroke="currentColor" fill="none" stroke-width="1.5">
>     <line x1="20" y1="36" x2="157" y2="36"/>
>     <polygon points="157,36 149,32 149,40" fill="currentColor" stroke="none"/>
>     <line x1="78" y1="36" x2="78" y2="92"/>
>     <rect x="92" y="54" width="32" height="24"/>
>     <line x1="78" y1="66" x2="92" y2="66"/>
>     <line x1="124" y1="66" x2="170" y2="66"/>
>     <line x1="170" y1="66" x2="170" y2="49"/>
>     <line x1="78" y1="92" x2="170" y2="92"/>
>     <line x1="170" y1="92" x2="170" y2="66"/>
>     <circle cx="170" cy="36" r="13"/>
>     <line x1="183" y1="36" x2="245" y2="36"/>
>     <polygon points="245,36 237,32 237,40" fill="currentColor" stroke="none"/>
>     <circle cx="258" cy="36" r="13"/>
>     <line x1="271" y1="36" x2="435" y2="36"/>
>     <polygon points="435,36 427,32 427,40" fill="currentColor" stroke="none"/>
>     <line x1="358" y1="36" x2="358" y2="86"/>
>     <rect x="332" y="56" width="32" height="24" transform="translate(10,-12)"/>
>     <line x1="358" y1="86" x2="316" y2="86"/>
>     <polygon points="316,76 316,96 298,86"/>
>     <line x1="298" y1="86" x2="258" y2="86"/>
>     <line x1="258" y1="86" x2="258" y2="49"/>
>     <polygon points="258,49 254,57 262,57" fill="currentColor" stroke="none"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="12" text-anchor="middle">
>     <text x="48" y="54">x(n)</text>
>     <text x="405" y="54">y(n)</text>
>     <text x="108" y="70">D</text>
>     <text x="358" y="60">D</text>
>     <text x="170" y="41" font-size="16">+</text>
>     <text x="258" y="41" font-size="16">+</text>
>     <text x="307" y="71">0,5</text>
>   </g>
> </svg>

> **Answer #1: Đáp ứng xung $h(n)$ của sơ đồ Hình BT 1-32a**
>
> *(Lưu ý: nhánh dưới của khối trái chỉ gồm một đường trễ $D$ đi vào bộ cộng, nối gọn từ $x(n)$ qua $D$ tới bộ cộng thứ nhất.)*
>
> Tách hệ thống thành hai khâu ghép nối tiếp:
>
> - **Khâu trái (không đệ quy):** $w(n) = x(n) + x(n-1) \implies h_1(n) = \delta(n) + \delta(n-1)$.
> - **Khâu phải (đệ quy bậc nhất):** $y(n) = w(n) + 0{,}5\,y(n-1) \implies h_2(n) = (0{,}5)^n u(n)$.
>
> Đáp ứng xung tổng quát:
>
> $$h(n) = h_1(n) * h_2(n) = h_2(n) + h_2(n-1) = (0{,}5)^n u(n) + (0{,}5)^{n-1} u(n-1)$$
>
> Rút gọn theo từng miền giá trị của $n$:
>
> - $n < 0$: $h(n) = 0$.
> - $n = 0$: $h(0) = 1$.
> - $n \ge 1$: $h(n) = (0{,}5)^n + 2(0{,}5)^n = 3(0{,}5)^n$.
>
> Vậy:
>
> $$h(n) = \delta(n) + 3(0{,}5)^n u(n-1)$$

> **Question #2: Đáp ứng xung $h(n)$ của sơ đồ Hình BT 1-32b**
>
> Tìm đáp ứng xung $h(n)$ của hệ thống ghép nối tiếp trên Hình BT 1-32b:
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 510 215" width="510" height="215">
>   <g stroke="currentColor" fill="none" stroke-width="1.5">
>     <line x1="15" y1="30" x2="152" y2="30"/>
>     <circle cx="165" cy="30" r="12"/>
>     <line x1="70" y1="30" x2="70" y2="186"/>
>     <rect x="54" y="46" width="32" height="22"/>
>     <rect x="54" y="96" width="32" height="22"/>
>     <rect x="54" y="146" width="32" height="22"/>
>     <line x1="70" y1="84" x2="153" y2="84"/>
>     <circle cx="165" cy="84" r="12"/>
>     <line x1="165" y1="72" x2="165" y2="42"/>
>     <line x1="70" y1="134" x2="153" y2="134"/>
>     <circle cx="165" cy="134" r="12"/>
>     <line x1="165" y1="122" x2="165" y2="96"/>
>     <line x1="70" y1="186" x2="165" y2="186"/>
>     <line x1="165" y1="186" x2="165" y2="146"/>
>     <line x1="177" y1="30" x2="318" y2="30"/>
>     <polygon points="318,21 318,39 334,30"/>
>     <line x1="334" y1="30" x2="398" y2="30"/>
>     <circle cx="410" cy="30" r="12"/>
>     <line x1="422" y1="30" x2="495" y2="30"/>
>     <polygon points="495,30 487,26 487,34" fill="currentColor" stroke="none"/>
>     <line x1="255" y1="30" x2="255" y2="186"/>
>     <rect x="239" y="46" width="32" height="22"/>
>     <rect x="239" y="96" width="32" height="22"/>
>     <rect x="239" y="146" width="32" height="22"/>
>     <line x1="255" y1="84" x2="318" y2="84"/>
>     <polygon points="318,75 318,93 334,84"/>
>     <line x1="334" y1="84" x2="398" y2="84"/>
>     <circle cx="410" cy="84" r="12"/>
>     <line x1="410" y1="72" x2="410" y2="42"/>
>     <line x1="255" y1="134" x2="318" y2="134"/>
>     <polygon points="318,125 318,143 334,134"/>
>     <line x1="334" y1="134" x2="398" y2="134"/>
>     <circle cx="410" cy="134" r="12"/>
>     <line x1="410" y1="122" x2="410" y2="96"/>
>     <line x1="255" y1="186" x2="318" y2="186"/>
>     <polygon points="318,177 318,195 334,186"/>
>     <line x1="334" y1="186" x2="410" y2="186"/>
>     <line x1="410" y1="186" x2="410" y2="146"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="11" text-anchor="middle">
>     <text x="38" y="48">x(n)</text>
>     <text x="466" y="48">y(n)</text>
>     <text x="70" y="61">D</text>
>     <text x="70" y="111">D</text>
>     <text x="70" y="161">D</text>
>     <text x="255" y="61">D</text>
>     <text x="255" y="111">D</text>
>     <text x="255" y="161">D</text>
>     <text x="326" y="17">0,5</text>
>     <text x="326" y="71">0,5</text>
>     <text x="326" y="121">0,5</text>
>     <text x="326" y="205">0,5</text>
>     <text x="165" y="34" font-size="15">+</text>
>     <text x="165" y="88" font-size="15">+</text>
>     <text x="165" y="138" font-size="15">+</text>
>     <text x="410" y="34" font-size="15">+</text>
>     <text x="410" y="88" font-size="15">+</text>
>     <text x="410" y="138" font-size="15">+</text>
>   </g>
> </svg>

> **Answer #2: Đáp ứng xung $h(n)$ của sơ đồ Hình BT 1-32b**
>
> Tách thành hai khâu FIR ghép nối tiếp:
>
> - **Khâu trái:** $h_1(n) = \delta(n) + \delta(n-1) + \delta(n-2) + \delta(n-3) = \text{rect}_4(n)$.
> - **Khâu phải:** $h_2(n) = 0{,}5[\delta(n) + \delta(n-1) + \delta(n-2) + \delta(n-3)] = 0{,}5\,\text{rect}_4(n)$.
>
> Đáp ứng xung tổng quát:
>
> $$h(n) = h_1(n) * h_2(n) = 0{,}5\,\left[\text{rect}_4(n) * \text{rect}_4(n)\right]$$
>
> Vì $\text{rect}_4(n) * \text{rect}_4(n) = \{1, 2, 3, 4, 3, 2, 1\}$ tại $n = 0 \dots 6$, nhân với $0{,}5$ ta thu được:
>
> $$h(n) = \left\{\frac{1}{2}, 1, \frac{3}{2}, 2, \frac{3}{2}, 1, \frac{1}{2}\right\} \text{ tại } n = 0, 1, 2, 3, 4, 5, 6$$
>
> (và bằng $0$ với các $n$ còn lại).

> **Question #3: Đáp ứng xung $h(n)$ của sơ đồ Hình BT 1-32c**
>
> Tìm đáp ứng xung $h(n)$ của hệ thống ghép nối tiếp trên Hình BT 1-32c:
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 460 155" width="460" height="155">
>   <g stroke="currentColor" fill="none" stroke-width="1.5">
>     <line x1="20" y1="30" x2="157" y2="30"/>
>     <circle cx="170" cy="30" r="13"/>
>     <line x1="78" y1="30" x2="78" y2="140"/>
>     <rect x="62" y="42" width="32" height="22"/>
>     <rect x="62" y="76" width="32" height="22"/>
>     <rect x="62" y="110" width="32" height="22"/>
>     <line x1="78" y1="140" x2="170" y2="140"/>
>     <line x1="170" y1="140" x2="170" y2="43"/>
>     <polygon points="170,43 166,51 174,51" fill="currentColor" stroke="none"/>
>     <line x1="183" y1="30" x2="245" y2="30"/>
>     <circle cx="258" cy="30" r="13"/>
>     <line x1="271" y1="30" x2="435" y2="30"/>
>     <polygon points="435,30 427,26 427,34" fill="currentColor" stroke="none"/>
>     <line x1="355" y1="30" x2="355" y2="90"/>
>     <rect x="339" y="48" width="32" height="24"/>
>     <line x1="355" y1="90" x2="258" y2="90"/>
>     <line x1="258" y1="90" x2="258" y2="43"/>
>     <polygon points="258,43 254,51 262,51" fill="currentColor" stroke="none"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="12" text-anchor="middle">
>     <text x="45" y="48">x(n)</text>
>     <text x="405" y="48">y(n)</text>
>     <text x="78" y="57">D</text>
>     <text x="78" y="91">D</text>
>     <text x="78" y="125">D</text>
>     <text x="355" y="64">D</text>
>     <text x="170" y="35" font-size="16">+</text>
>     <text x="258" y="35" font-size="16">+</text>
>   </g>
> </svg>

> **Answer #3: Đáp ứng xung $h(n)$ của sơ đồ Hình BT 1-32c**
>
> Tách thành hai khâu ghép nối tiếp:
>
> - **Khâu trái:** $w(n) = x(n) + x(n-3) \implies h_1(n) = \delta(n) + \delta(n-3)$.
> - **Khâu phải (phản hồi hệ số $1$):** $y(n) = w(n) + y(n-1) \implies h_2(n) = u(n)$.
>
> Đáp ứng xung tổng quát:
>
> $$h(n) = h_1(n) * h_2(n) = u(n) + u(n-3) = \begin{cases} 0 & n < 0 \\ 1 & 0 \le n \le 2 \\ 2 & n \ge 3 \end{cases}$$

#### Đề bài

**Bài tập 1-33.** Hãy tìm đáp ứng xung $h(n)$ và xét sự ổn định của các hệ thống cho trên Hình BT 1-33a và 1-33b.

> **Question #1: Đáp ứng xung và ổn định của hệ Hình BT 1-33a**
>
> Tìm $h(n)$ và xét tính ổn định BIBO của hệ thống trên Hình BT 1-33a:
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 460 115" width="460" height="115">
>   <g stroke="currentColor" fill="none" stroke-width="1.5">
>     <line x1="20" y1="34" x2="98" y2="34"/>
>     <polygon points="98,34 90,30 90,38" fill="currentColor" stroke="none"/>
>     <circle cx="111" cy="34" r="13"/>
>     <line x1="124" y1="34" x2="255" y2="34"/>
>     <polygon points="255,34 247,30 247,38" fill="currentColor" stroke="none"/>
>     <line x1="196" y1="34" x2="196" y2="86"/>
>     <rect x="180" y="48" width="32" height="24"/>
>     <line x1="196" y1="86" x2="160" y2="86"/>
>     <polygon points="160,76 160,96 142,86"/>
>     <line x1="142" y1="86" x2="111" y2="86"/>
>     <line x1="111" y1="86" x2="111" y2="47"/>
>     <polygon points="111,47 107,55 115,55" fill="currentColor" stroke="none"/>
>     <circle cx="268" cy="34" r="13"/>
>     <line x1="281" y1="34" x2="435" y2="34"/>
>     <polygon points="435,34 427,30 427,38" fill="currentColor" stroke="none"/>
>     <line x1="358" y1="34" x2="358" y2="86"/>
>     <rect x="342" y="48" width="32" height="24"/>
>     <line x1="358" y1="86" x2="320" y2="86"/>
>     <polygon points="320,76 320,96 302,86"/>
>     <line x1="302" y1="86" x2="268" y2="86"/>
>     <line x1="268" y1="86" x2="268" y2="47"/>
>     <polygon points="268,47 264,55 272,55" fill="currentColor" stroke="none"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="12" text-anchor="middle">
>     <text x="54" y="52">x(n)</text>
>     <text x="405" y="52">y(n)</text>
>     <text x="196" y="64">D</text>
>     <text x="358" y="64">D</text>
>     <text x="151" y="106">0,2</text>
>     <text x="311" y="106">0,4</text>
>     <text x="111" y="39" font-size="16">+</text>
>     <text x="268" y="39" font-size="16">+</text>
>   </g>
> </svg>

> **Answer #1: Đáp ứng xung và ổn định của hệ Hình BT 1-33a**
>
> Hệ gồm hai khâu đệ quy bậc nhất ghép nối tiếp:
>
> - Khâu trái: $w(n) = x(n) + 0{,}2\,w(n-1) \implies h_1(n) = (0{,}2)^n u(n)$.
> - Khâu phải: $y(n) = w(n) + 0{,}4\,y(n-1) \implies h_2(n) = (0{,}4)^n u(n)$.
>
> Tính tích chập với $n \ge 0$:
>
> $$h(n) = \sum_{k=0}^{n} (0{,}2)^k (0{,}4)^{n-k} = (0{,}4)^n \sum_{k=0}^{n} \left(\frac{1}{2}\right)^k = (0{,}4)^n \cdot \frac{1 - (1/2)^{n+1}}{1 - 1/2}$$
>
> $$h(n) = 2(0{,}4)^n - (0{,}2)^n \quad (n \ge 0)$$
>
> Vậy $h(n) = \left[2(0{,}4)^n - (0{,}2)^n\right] u(n)$.
>
> **Xét tính ổn định:** với mọi $n \ge 0$, $2(0{,}4)^n > (0{,}2)^n$ nên $h(n) > 0$:
>
> $$\sum_{n=-\infty}^{\infty} |h(n)| = \frac{2}{1 - 0{,}4} - \frac{1}{1 - 0{,}2} = \frac{10}{3} - \frac{5}{4} = \frac{25}{12} < \infty$$
>
> **Kết luận:** Hệ thống **ổn định** (cũng thấy trực tiếp vì hai hệ con đều ổn định do $|0{,}2| < 1$ và $|0{,}4| < 1$).

> **Question #2: Đáp ứng xung và ổn định của hệ Hình BT 1-33b**
>
> Tìm $h(n)$ và xét tính ổn định BIBO của hệ thống trên Hình BT 1-33b:
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 500 175" width="500" height="175">
>   <g stroke="currentColor" fill="none" stroke-width="1.5">
>     <line x1="15" y1="36" x2="62" y2="36"/>
>     <polygon points="62,36 54,32 54,40" fill="currentColor" stroke="none"/>
>     <rect x="62" y="22" width="36" height="28"/>
>     <line x1="98" y1="36" x2="128" y2="36"/>
>     <rect x="128" y="22" width="36" height="28"/>
>     <line x1="164" y1="36" x2="194" y2="36"/>
>     <rect x="194" y="22" width="36" height="28"/>
>     <line x1="230" y1="36" x2="294" y2="36"/>
>     <polygon points="294,36 286,32 286,40" fill="currentColor" stroke="none"/>
>     <circle cx="307" cy="36" r="13"/>
>     <line x1="320" y1="36" x2="475" y2="36"/>
>     <polygon points="475,36 467,32 467,40" fill="currentColor" stroke="none"/>
>     <line x1="408" y1="36" x2="408" y2="148"/>
>     <rect x="392" y="54" width="32" height="24"/>
>     <rect x="392" y="108" width="32" height="24"/>
>     <line x1="408" y1="92" x2="368" y2="92"/>
>     <polygon points="368,82 368,102 350,92"/>
>     <line x1="350" y1="92" x2="320" y2="92"/>
>     <circle cx="307" cy="92" r="13"/>
>     <line x1="307" y1="79" x2="307" y2="49"/>
>     <polygon points="307,49 303,57 311,57" fill="currentColor" stroke="none"/>
>     <line x1="408" y1="148" x2="368" y2="148"/>
>     <polygon points="368,138 368,158 350,148"/>
>     <line x1="350" y1="148" x2="307" y2="148"/>
>     <line x1="307" y1="148" x2="307" y2="105"/>
>     <polygon points="307,105 303,113 311,113" fill="currentColor" stroke="none"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="12" text-anchor="middle">
>     <text x="38" y="54">x(n)</text>
>     <text x="448" y="54">y(n)</text>
>     <text x="80" y="40">D</text>
>     <text x="146" y="40">D</text>
>     <text x="212" y="40">D</text>
>     <text x="408" y="70">D</text>
>     <text x="408" y="124">D</text>
>     <text x="359" y="77">0,3</text>
>     <text x="359" y="133">0,5</text>
>     <text x="307" y="41" font-size="16">+</text>
>     <text x="307" y="97" font-size="16">+</text>
>   </g>
> </svg>

> **Answer #2: Đáp ứng xung và ổn định của hệ Hình BT 1-33b**
>
> Từ sơ đồ, phương trình sai phân của hệ thống là:
>
> $$y(n) - 0{,}3\,y(n-1) - 0{,}5\,y(n-2) = x(n-3)$$
>
> Đặt $h_2(n)$ là đáp ứng xung của khối đệ quy bên phải ($y(n) - 0{,}3y(n-1) - 0{,}5y(n-2) = w(n)$), khi đó do nhánh trái trễ $3$ mẫu ($h_1(n) = \delta(n-3)$) nên $h(n) = h_2(n-3)$.
>
> Phương trình đặc trưng:
>
> $$\lambda^2 - 0{,}3\lambda - 0{,}5 = 0 \implies \lambda_{1,2} = \frac{3 \pm \sqrt{209}}{20}$$
>
> Giá trị xấp xỉ: $\lambda_1 \approx 0{,}8728$ và $\lambda_2 \approx -0{,}5728$.
>
> Với $h_2(0) = 1$, $h_2(1) = 0{,}3 = \lambda_1 + \lambda_2$, ta thu được:
>
> $$h_2(n) = \frac{\lambda_1^{n+1} - \lambda_2^{n+1}}{\lambda_1 - \lambda_2}\,u(n)$$
>
> Dịch phải $3$ mẫu thu được đáp ứng xung toàn hệ thống:
>
> $$h(n) = \frac{10}{\sqrt{209}}\left[\left(\frac{3 + \sqrt{209}}{20}\right)^{n-2} - \left(\frac{3 - \sqrt{209}}{20}\right)^{n-2}\right] u(n - 3)$$
>
> **Xét tính ổn định:** vì $|\lambda_1| \approx 0{,}8728 < 1$ và $|\lambda_2| \approx 0{,}5728 < 1$, nên $\sum_{n=-\infty}^{\infty} |h(n)| < \infty$.
>
> **Kết luận:** Hệ thống **ổn định**.


#### Đề bài

**Bài tập 1-34.** Hãy vẽ sơ đồ thực hiện các hệ thống được mô tả bởi các phương trình sai phân tuyến tính hệ số hằng sau đây (sử dụng các phần tử cơ bản theo chuẩn giáo trình: bộ trễ `D`, bộ cộng `+`, bộ nhân tam giác).

> **Question #1: Sơ đồ thực hiện câu a**
>
> Vẽ sơ đồ thực hiện hệ thống mô tả bởi phương trình sai phân:
>
> $$y(n) - 2\,y(n-1) + 3\,y(n-2) = x(n) + x(n-1) + 2\,x(n-4)$$

> **Answer #1: Sơ đồ thực hiện câu a**
>
> Biến đổi về dạng chuẩn tính $y(n)$:
>
> $$y(n) = x(n) + x(n-1) + 2\,x(n-4) + 2\,y(n-1) - 3\,y(n-2)$$
>
> Đây là hệ **đệ quy** bậc $N = 2, M = 4$. Nhánh trái có $4$ bộ trễ $D$ (lấy ra tại $x(n), x(n-1), x(n-4)$ với hệ số $1, 1, 2$); nhánh phản hồi có $2$ bộ trễ $D$ (lấy ra tại $y(n-1), y(n-2)$ với hệ số $2, -3$).
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 540 250" width="540" height="250">
>   <g stroke="currentColor" fill="none" stroke-width="1.5">
>     <line x1="20" y1="30" x2="218" y2="30"/>
>     <circle cx="230" cy="30" r="12"/>
>     <line x1="242" y1="30" x2="288" y2="30"/>
>     <circle cx="300" cy="30" r="12"/>
>     <line x1="312" y1="30" x2="515" y2="30"/>
>     <polygon points="515,30 507,26 507,34" fill="currentColor" stroke="none"/>
>     <line x1="88" y1="30" x2="88" y2="230"/>
>     <rect x="72" y="42" width="32" height="24"/>
>     <rect x="72" y="92" width="32" height="24"/>
>     <rect x="72" y="142" width="32" height="24"/>
>     <rect x="72" y="192" width="32" height="24"/>
>     <line x1="88" y1="80" x2="218" y2="80"/>
>     <circle cx="230" cy="80" r="12"/>
>     <line x1="230" y1="68" x2="230" y2="42"/>
>     <polygon points="230,42 226,49 234,49" fill="currentColor" stroke="none"/>
>     <line x1="88" y1="230" x2="148" y2="230"/>
>     <polygon points="148,220 148,240 166,230"/>
>     <line x1="166" y1="230" x2="230" y2="230"/>
>     <line x1="230" y1="230" x2="230" y2="92"/>
>     <polygon points="230,92 226,99 234,99" fill="currentColor" stroke="none"/>
>     <line x1="448" y1="30" x2="448" y2="130"/>
>     <rect x="432" y="42" width="32" height="24"/>
>     <rect x="432" y="92" width="32" height="24"/>
>     <line x1="448" y1="80" x2="386" y2="80"/>
>     <polygon points="386,70 386,90 368,80"/>
>     <line x1="368" y1="80" x2="312" y2="80"/>
>     <circle cx="300" cy="80" r="12"/>
>     <line x1="300" y1="68" x2="300" y2="42"/>
>     <polygon points="300,42 296,49 304,49" fill="currentColor" stroke="none"/>
>     <line x1="448" y1="130" x2="386" y2="130"/>
>     <polygon points="386,120 386,140 368,130"/>
>     <line x1="368" y1="130" x2="300" y2="130"/>
>     <line x1="300" y1="130" x2="300" y2="92"/>
>     <polygon points="300,92 296,99 304,99" fill="currentColor" stroke="none"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="12" text-anchor="middle">
>     <text x="45" y="48">x(n)</text>
>     <text x="488" y="48">y(n)</text>
>     <text x="88" y="58">D</text>
>     <text x="88" y="108">D</text>
>     <text x="88" y="158">D</text>
>     <text x="88" y="208">D</text>
>     <text x="157" y="216">2</text>
>     <text x="448" y="58">D</text>
>     <text x="448" y="108">D</text>
>     <text x="377" y="66">2</text>
>     <text x="377" y="116">-3</text>
>     <text x="230" y="34" font-size="15">+</text>
>     <text x="230" y="84" font-size="15">+</text>
>     <text x="300" y="34" font-size="15">+</text>
>     <text x="300" y="84" font-size="15">+</text>
>   </g>
> </svg>

> **Question #2: Sơ đồ thực hiện câu b**
>
> Vẽ sơ đồ thực hiện hệ thống mô tả bởi phương trình sai phân:
>
> $$5\,y(n) + 3\,y(n-1) + 6\,y(n-4) = x(n) + 3\,x(n-2) + 5\,x(n-3)$$

> **Answer #2: Sơ đồ thực hiện câu b**
>
> Chia hai vế cho $5$ để chuẩn hóa hệ số của $y(n)$ bằng $1$:
>
> $$y(n) = \frac{1}{5}x(n) + \frac{3}{5}x(n-2) + x(n-3) - \frac{3}{5}y(n-1) - \frac{6}{5}y(n-4)$$
>
> Đây là hệ **đệ quy** bậc $N = 4, M = 3$.
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 540 250" width="540" height="250">
>   <g stroke="currentColor" fill="none" stroke-width="1.5">
>     <line x1="20" y1="30" x2="148" y2="30"/>
>     <polygon points="148,20 148,40 166,30"/>
>     <line x1="166" y1="30" x2="218" y2="30"/>
>     <circle cx="230" cy="30" r="12"/>
>     <line x1="242" y1="30" x2="288" y2="30"/>
>     <circle cx="300" cy="30" r="12"/>
>     <line x1="312" y1="30" x2="515" y2="30"/>
>     <polygon points="515,30 507,26 507,34" fill="currentColor" stroke="none"/>
>     <line x1="88" y1="30" x2="88" y2="180"/>
>     <rect x="72" y="42" width="32" height="24"/>
>     <rect x="72" y="92" width="32" height="24"/>
>     <rect x="72" y="142" width="32" height="24"/>
>     <line x1="88" y1="130" x2="148" y2="130"/>
>     <polygon points="148,120 148,140 166,130"/>
>     <line x1="166" y1="130" x2="218" y2="130"/>
>     <circle cx="230" cy="130" r="12"/>
>     <line x1="230" y1="118" x2="230" y2="42"/>
>     <polygon points="230,42 226,49 234,49" fill="currentColor" stroke="none"/>
>     <line x1="88" y1="180" x2="230" y2="180"/>
>     <line x1="230" y1="180" x2="230" y2="142"/>
>     <polygon points="230,142 226,149 234,149" fill="currentColor" stroke="none"/>
>     <line x1="448" y1="30" x2="448" y2="230"/>
>     <rect x="432" y="42" width="32" height="24"/>
>     <rect x="432" y="92" width="32" height="24"/>
>     <rect x="432" y="142" width="32" height="24"/>
>     <rect x="432" y="192" width="32" height="24"/>
>     <line x1="448" y1="80" x2="386" y2="80"/>
>     <polygon points="386,70 386,90 368,80"/>
>     <line x1="368" y1="80" x2="312" y2="80"/>
>     <circle cx="300" cy="80" r="12"/>
>     <line x1="300" y1="68" x2="300" y2="42"/>
>     <polygon points="300,42 296,49 304,49" fill="currentColor" stroke="none"/>
>     <line x1="448" y1="230" x2="386" y2="230"/>
>     <polygon points="386,220 386,240 368,230"/>
>     <line x1="368" y1="230" x2="300" y2="230"/>
>     <line x1="300" y1="230" x2="300" y2="92"/>
>     <polygon points="300,92 296,99 304,99" fill="currentColor" stroke="none"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="11" text-anchor="middle">
>     <text x="45" y="48">x(n)</text>
>     <text x="488" y="48">y(n)</text>
>     <text x="88" y="58">D</text>
>     <text x="88" y="108">D</text>
>     <text x="88" y="158">D</text>
>     <text x="157" y="16">1/5</text>
>     <text x="157" y="116">3/5</text>
>     <text x="448" y="58">D</text>
>     <text x="448" y="108">D</text>
>     <text x="448" y="158">D</text>
>     <text x="448" y="208">D</text>
>     <text x="377" y="66">-3/5</text>
>     <text x="377" y="216">-6/5</text>
>     <text x="230" y="34" font-size="15">+</text>
>     <text x="230" y="134" font-size="15">+</text>
>     <text x="300" y="34" font-size="15">+</text>
>     <text x="300" y="84" font-size="15">+</text>
>   </g>
> </svg>

> **Question #3: Sơ đồ thực hiện câu c**
>
> Vẽ sơ đồ thực hiện hệ thống mô tả bởi phương trình sai phân:
>
> $$2\,y(n) + 6\,y(n-3) + 3\,y(n-4) = x(n)$$

> **Answer #3: Sơ đồ thực hiện câu c**
>
> Chia hai vế cho $2$:
>
> $$y(n) = \frac{1}{2}x(n) - 3\,y(n-3) - \frac{3}{2}y(n-4)$$
>
> Đây là hệ **đệ quy thuần túy** bậc $N = 4, M = 0$.
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 460 250" width="460" height="250">
>   <g stroke="currentColor" fill="none" stroke-width="1.5">
>     <line x1="20" y1="30" x2="108" y2="30"/>
>     <polygon points="108,20 108,40 126,30"/>
>     <line x1="126" y1="30" x2="198" y2="30"/>
>     <circle cx="210" cy="30" r="12"/>
>     <line x1="222" y1="30" x2="435" y2="30"/>
>     <polygon points="435,30 427,26 427,34" fill="currentColor" stroke="none"/>
>     <line x1="365" y1="30" x2="365" y2="230"/>
>     <rect x="349" y="42" width="32" height="24"/>
>     <rect x="349" y="92" width="32" height="24"/>
>     <rect x="349" y="142" width="32" height="24"/>
>     <rect x="349" y="192" width="32" height="24"/>
>     <line x1="365" y1="180" x2="300" y2="180"/>
>     <polygon points="300,170 300,190 282,180"/>
>     <line x1="282" y1="180" x2="222" y2="180"/>
>     <circle cx="210" cy="180" r="12"/>
>     <line x1="210" y1="168" x2="210" y2="42"/>
>     <polygon points="210,42 206,49 214,49" fill="currentColor" stroke="none"/>
>     <line x1="365" y1="230" x2="300" y2="230"/>
>     <polygon points="300,220 300,240 282,230"/>
>     <line x1="282" y1="230" x2="210" y2="230"/>
>     <line x1="210" y1="230" x2="210" y2="192"/>
>     <polygon points="210,192 206,199 214,199" fill="currentColor" stroke="none"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="12" text-anchor="middle">
>     <text x="48" y="48">x(n)</text>
>     <text x="405" y="48">y(n)</text>
>     <text x="117" y="16">1/2</text>
>     <text x="365" y="58">D</text>
>     <text x="365" y="108">D</text>
>     <text x="365" y="158">D</text>
>     <text x="365" y="208">D</text>
>     <text x="291" y="166">-3</text>
>     <text x="291" y="216">-3/2</text>
>     <text x="210" y="34" font-size="15">+</text>
>     <text x="210" y="184" font-size="15">+</text>
>   </g>
> </svg>

> **Question #4: Sơ đồ thực hiện câu d**
>
> Vẽ sơ đồ thực hiện hệ thống mô tả bởi phương trình sai phân:
>
> $$3\,y(n) = x(n-1) + 3\,x(n-3) + 4\,x(n-5)$$

> **Answer #4: Sơ đồ thực hiện câu d**
>
> Chia hai vế cho $3$:
>
> $$y(n) = \frac{1}{3}x(n-1) + x(n-3) + \frac{4}{3}x(n-5)$$
>
> Đây là hệ **không đệ quy (FIR)** bậc $M = 5$ (không có nhánh phản hồi, không có nhánh $b_0$ trực tiếp).
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 420 295" width="420" height="295">
>   <g stroke="currentColor" fill="none" stroke-width="1.5">
>     <line x1="20" y1="26" x2="90" y2="26"/>
>     <line x1="90" y1="26" x2="90" y2="276"/>
>     <rect x="74" y="38" width="32" height="22"/>
>     <rect x="74" y="88" width="32" height="22"/>
>     <rect x="74" y="138" width="32" height="22"/>
>     <rect x="74" y="188" width="32" height="22"/>
>     <rect x="74" y="238" width="32" height="22"/>
>     <line x1="90" y1="74" x2="184" y2="74"/>
>     <polygon points="184,64 184,84 202,74"/>
>     <line x1="202" y1="74" x2="288" y2="74"/>
>     <circle cx="300" cy="74" r="12"/>
>     <line x1="312" y1="74" x2="395" y2="74"/>
>     <polygon points="395,74 387,70 387,78" fill="currentColor" stroke="none"/>
>     <line x1="90" y1="174" x2="288" y2="174"/>
>     <circle cx="300" cy="174" r="12"/>
>     <line x1="300" y1="162" x2="300" y2="86"/>
>     <polygon points="300,86 296,93 304,93" fill="currentColor" stroke="none"/>
>     <line x1="90" y1="276" x2="184" y2="276"/>
>     <polygon points="184,266 184,286 202,276"/>
>     <line x1="202" y1="276" x2="300" y2="276"/>
>     <line x1="300" y1="276" x2="300" y2="186"/>
>     <polygon points="300,186 296,193 304,193" fill="currentColor" stroke="none"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="12" text-anchor="middle">
>     <text x="48" y="44">x(n)</text>
>     <text x="360" y="92">y(n)</text>
>     <text x="90" y="53">D</text>
>     <text x="90" y="103">D</text>
>     <text x="90" y="153">D</text>
>     <text x="90" y="203">D</text>
>     <text x="90" y="253">D</text>
>     <text x="193" y="60">1/3</text>
>     <text x="193" y="262">4/3</text>
>     <text x="300" y="78" font-size="15">+</text>
>     <text x="300" y="178" font-size="15">+</text>
>   </g>
> </svg>

#### Đề bài

**Bài tập 1-35.** Hãy vẽ sơ đồ thực hiện, tìm đáp ứng xung $h(n)$ và xét sự ổn định của các hệ thống được mô tả bởi các phương trình sai phân tuyến tính hệ số hằng sau đây:

- a) $y(n) - 0{,}2\,y(n-1) = 2\,x(n) + 3\,x(n-1) + 4\,x(n-2)$
- b) $y(n) - \dfrac{1}{2}\,y(n-1) - \dfrac{1}{3}\,y(n-2) = x(n)$
- c) $4\,y(n) - 2\,y(n-1) - y(n-2) = 2\,x(n) + x(n-1)$

> **Question #1: Sơ đồ thực hiện câu a**
>
> Vẽ sơ đồ thực hiện hệ thống $y(n) - 0{,}2\,y(n-1) = 2\,x(n) + 3\,x(n-1) + 4\,x(n-2)$.

> **Answer #1: Sơ đồ thực hiện câu a**
>
> Viết lại dưới dạng chuẩn:
>
> $$y(n) = 2\,x(n) + 3\,x(n-1) + 4\,x(n-2) + 0{,}2\,y(n-1)$$
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 540 165" width="540" height="165">
>   <g stroke="currentColor" fill="none" stroke-width="1.5">
>     <line x1="20" y1="30" x2="148" y2="30"/>
>     <polygon points="148,20 148,40 166,30"/>
>     <line x1="166" y1="30" x2="218" y2="30"/>
>     <circle cx="230" cy="30" r="12"/>
>     <line x1="242" y1="30" x2="288" y2="30"/>
>     <circle cx="300" cy="30" r="12"/>
>     <line x1="312" y1="30" x2="515" y2="30"/>
>     <polygon points="515,30 507,26 507,34" fill="currentColor" stroke="none"/>
>     <line x1="88" y1="30" x2="88" y2="140"/>
>     <rect x="72" y="46" width="32" height="24"/>
>     <rect x="72" y="100" width="32" height="24"/>
>     <line x1="88" y1="86" x2="148" y2="86"/>
>     <polygon points="148,76 148,96 166,86"/>
>     <line x1="166" y1="86" x2="218" y2="86"/>
>     <circle cx="230" cy="86" r="12"/>
>     <line x1="230" y1="74" x2="230" y2="42"/>
>     <polygon points="230,42 226,49 234,49" fill="currentColor" stroke="none"/>
>     <line x1="88" y1="140" x2="148" y2="140"/>
>     <polygon points="148,130 148,150 166,140"/>
>     <line x1="166" y1="140" x2="230" y2="140"/>
>     <line x1="230" y1="140" x2="230" y2="98"/>
>     <polygon points="230,98 226,105 234,105" fill="currentColor" stroke="none"/>
>     <line x1="448" y1="30" x2="448" y2="86"/>
>     <rect x="432" y="46" width="32" height="24"/>
>     <line x1="448" y1="86" x2="386" y2="86"/>
>     <polygon points="386,76 386,96 368,86"/>
>     <line x1="368" y1="86" x2="300" y2="86"/>
>     <line x1="300" y1="86" x2="300" y2="42"/>
>     <polygon points="300,42 296,49 304,49" fill="currentColor" stroke="none"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="12" text-anchor="middle">
>     <text x="45" y="48">x(n)</text>
>     <text x="488" y="48">y(n)</text>
>     <text x="88" y="62">D</text>
>     <text x="88" y="116">D</text>
>     <text x="157" y="16">2</text>
>     <text x="157" y="72">3</text>
>     <text x="157" y="126">4</text>
>     <text x="448" y="62">D</text>
>     <text x="377" y="108">0,2</text>
>     <text x="230" y="34" font-size="15">+</text>
>     <text x="230" y="90" font-size="15">+</text>
>     <text x="300" y="34" font-size="15">+</text>
>   </g>
> </svg>

> **Question #2: Đáp ứng xung và ổn định câu a**
>
> Tìm đáp ứng xung $h(n)$ và xét tính ổn định của hệ $y(n) - 0{,}2\,y(n-1) = 2\,x(n) + 3\,x(n-1) + 4\,x(n-2)$.

> **Answer #2: Đáp ứng xung và ổn định câu a**
>
> Hệ là nối tiếp của khâu FIR ($h_1(n) = 2\delta(n) + 3\delta(n-1) + 4\delta(n-2)$) và khâu đệ quy bậc $1$ ($h_2(n) = (0{,}2)^n u(n)$).
>
> Do đó:
>
> $$h(n) = 2(0{,}2)^n u(n) + 3(0{,}2)^{n-1} u(n-1) + 4(0{,}2)^{n-2} u(n-2)$$
>
> Viết gọn từng giá trị (với $n \ge 2$, hệ số $(0{,}2)^n$ là $2 + 3\cdot 5 + 4\cdot 25 = 117$):
>
> $$h(n) = \begin{cases} 0 & n < 0 \\ 2 & n = 0 \\ 3{,}4 & n = 1 \\ 117\,(0{,}2)^n & n \ge 2 \end{cases}$$
>
> **Xét ổn định:** do $h(n) \ge 0$ với mọi $n$ và $|0{,}2| < 1$:
>
> $$\sum_{n=-\infty}^{\infty} |h(n)| = (2 + 3 + 4)\sum_{n=0}^{\infty} (0{,}2)^n = \frac{9}{1 - 0{,}2} = 11{,}25 < \infty$$
>
> **Kết luận:** Hệ thống **ổn định**.

> **Question #3: Sơ đồ thực hiện câu b**
>
> Vẽ sơ đồ thực hiện hệ thống $y(n) - \frac{1}{2}\,y(n-1) - \frac{1}{3}\,y(n-2) = x(n)$.

> **Answer #3: Sơ đồ thực hiện câu b**
>
> Viết lại dưới dạng chuẩn (hệ đệ quy thuần túy bậc $2$):
>
> $$y(n) = x(n) + \frac{1}{2}\,y(n-1) + \frac{1}{3}\,y(n-2)$$
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 420 165" width="420" height="165">
>   <g stroke="currentColor" fill="none" stroke-width="1.5">
>     <line x1="20" y1="30" x2="148" y2="30"/>
>     <polygon points="148,30 140,26 140,34" fill="currentColor" stroke="none"/>
>     <circle cx="160" cy="30" r="12"/>
>     <line x1="172" y1="30" x2="395" y2="30"/>
>     <polygon points="395,30 387,26 387,34" fill="currentColor" stroke="none"/>
>     <line x1="318" y1="30" x2="318" y2="140"/>
>     <rect x="302" y="46" width="32" height="24"/>
>     <rect x="302" y="100" width="32" height="24"/>
>     <line x1="318" y1="86" x2="254" y2="86"/>
>     <polygon points="254,76 254,96 236,86"/>
>     <line x1="236" y1="86" x2="172" y2="86"/>
>     <circle cx="160" cy="86" r="12"/>
>     <line x1="160" y1="74" x2="160" y2="42"/>
>     <polygon points="160,42 156,49 164,49" fill="currentColor" stroke="none"/>
>     <line x1="318" y1="140" x2="254" y2="140"/>
>     <polygon points="254,130 254,150 236,140"/>
>     <line x1="236" y1="140" x2="160" y2="140"/>
>     <line x1="160" y1="140" x2="160" y2="98"/>
>     <polygon points="160,98 156,105 164,105" fill="currentColor" stroke="none"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="12" text-anchor="middle">
>     <text x="68" y="48">x(n)</text>
>     <text x="364" y="48">y(n)</text>
>     <text x="318" y="62">D</text>
>     <text x="318" y="116">D</text>
>     <text x="245" y="72">1/2</text>
>     <text x="245" y="126">1/3</text>
>     <text x="160" y="34" font-size="15">+</text>
>     <text x="160" y="90" font-size="15">+</text>
>   </g>
> </svg>

> **Question #4: Đáp ứng xung và ổn định câu b**
>
> Tìm đáp ứng xung $h(n)$ và xét tính ổn định của hệ $y(n) - \frac{1}{2}\,y(n-1) - \frac{1}{3}\,y(n-2) = x(n)$.

> **Answer #4: Đáp ứng xung và ổn định câu b**
>
> Phương trình đặc trưng:
>
> $$\lambda^2 - \frac{1}{2}\lambda - \frac{1}{3} = 0 \implies \lambda_{1,2} = \frac{3 \pm \sqrt{57}}{12}$$
>
> Xấp xỉ: $\lambda_1 \approx 0{,}8792$ và $\lambda_2 \approx -0{,}3792$.
>
> Với $h(0) = 1$, $h(1) = \frac{1}{2} = \lambda_1 + \lambda_2$ và $\lambda_1 - \lambda_2 = \frac{\sqrt{57}}{6}$, đáp ứng xung có dạng:
>
> $$h(n) = \frac{\lambda_1^{n+1} - \lambda_2^{n+1}}{\lambda_1 - \lambda_2}\,u(n) = \frac{6}{\sqrt{57}}\left[\left(\frac{3 + \sqrt{57}}{12}\right)^{n+1} - \left(\frac{3 - \sqrt{57}}{12}\right)^{n+1}\right] u(n)$$
>
> **Xét ổn định:** cả hai nghiệm đều thỏa $|\lambda_1| \approx 0{,}8792 < 1$ và $|\lambda_2| \approx 0{,}3792 < 1$, nên $\sum_{n=0}^{\infty} |h(n)| < \infty$.
>
> **Kết luận:** Hệ thống **ổn định**.

> **Question #5: Sơ đồ thực hiện câu c**
>
> Vẽ sơ đồ thực hiện hệ thống $4\,y(n) - 2\,y(n-1) - y(n-2) = 2\,x(n) + x(n-1)$.

> **Answer #5: Sơ đồ thực hiện câu c**
>
> Chia hai vế cho $4$ để chuẩn hóa hệ số của $y(n)$ bằng $1$:
>
> $$y(n) = \frac{1}{2}x(n) + \frac{1}{4}x(n-1) + \frac{1}{2}y(n-1) + \frac{1}{4}y(n-2)$$
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 540 165" width="540" height="165">
>   <g stroke="currentColor" fill="none" stroke-width="1.5">
>     <line x1="20" y1="30" x2="148" y2="30"/>
>     <polygon points="148,20 148,40 166,30"/>
>     <line x1="166" y1="30" x2="218" y2="30"/>
>     <circle cx="230" cy="30" r="12"/>
>     <line x1="242" y1="30" x2="288" y2="30"/>
>     <circle cx="300" cy="30" r="12"/>
>     <line x1="312" y1="30" x2="515" y2="30"/>
>     <polygon points="515,30 507,26 507,34" fill="currentColor" stroke="none"/>
>     <line x1="88" y1="30" x2="88" y2="86"/>
>     <rect x="72" y="46" width="32" height="24"/>
>     <line x1="88" y1="86" x2="148" y2="86"/>
>     <polygon points="148,76 148,96 166,86"/>
>     <line x1="166" y1="86" x2="230" y2="86"/>
>     <line x1="230" y1="86" x2="230" y2="42"/>
>     <polygon points="230,42 226,49 234,49" fill="currentColor" stroke="none"/>
>     <line x1="448" y1="30" x2="448" y2="140"/>
>     <rect x="432" y="46" width="32" height="24"/>
>     <rect x="432" y="100" width="32" height="24"/>
>     <line x1="448" y1="86" x2="386" y2="86"/>
>     <polygon points="386,76 386,96 368,86"/>
>     <line x1="368" y1="86" x2="312" y2="86"/>
>     <circle cx="300" cy="86" r="12"/>
>     <line x1="300" y1="74" x2="300" y2="42"/>
>     <polygon points="300,42 296,49 304,49" fill="currentColor" stroke="none"/>
>     <line x1="448" y1="140" x2="386" y2="140"/>
>     <polygon points="386,130 386,150 368,140"/>
>     <line x1="368" y1="140" x2="300" y2="140"/>
>     <line x1="300" y1="140" x2="300" y2="98"/>
>     <polygon points="300,98 296,105 304,105" fill="currentColor" stroke="none"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="12" text-anchor="middle">
>     <text x="45" y="48">x(n)</text>
>     <text x="488" y="48">y(n)</text>
>     <text x="88" y="62">D</text>
>     <text x="157" y="16">1/2</text>
>     <text x="157" y="72">1/4</text>
>     <text x="448" y="62">D</text>
>     <text x="448" y="116">D</text>
>     <text x="377" y="72">1/2</text>
>     <text x="377" y="126">1/4</text>
>     <text x="230" y="34" font-size="15">+</text>
>     <text x="300" y="34" font-size="15">+</text>
>     <text x="300" y="90" font-size="15">+</text>
>   </g>
> </svg>

> **Question #6: Đáp ứng xung và ổn định câu c**
>
> Tìm đáp ứng xung $h(n)$ và xét tính ổn định của hệ $4\,y(n) - 2\,y(n-1) - y(n-2) = 2\,x(n) + x(n-1)$.

> **Answer #6: Đáp ứng xung và ổn định câu c**
>
> Sau khi chia hai vế cho $4$: $y(n) - \frac{1}{2}y(n-1) - \frac{1}{4}y(n-2) = \frac{1}{2}x(n) + \frac{1}{4}x(n-1)$.
>
> Phương trình đặc trưng:
>
> $$\lambda^2 - \frac{1}{2}\lambda - \frac{1}{4} = 0 \implies \lambda_{1,2} = \frac{1 \pm \sqrt{5}}{4}$$
>
> Xấp xỉ: $\lambda_1 \approx 0{,}8090$ và $\lambda_2 \approx -0{,}3090$, với $\lambda_1 - \lambda_2 = \frac{\sqrt{5}}{2}$.
>
> Gọi $h_0(n) = \frac{\lambda_1^{n+1} - \lambda_2^{n+1}}{\lambda_1 - \lambda_2}\,u(n)$ là đáp ứng xung ứng với vế phải $\delta(n)$. Khi đó:
>
> $$h(n) = \frac{1}{2}h_0(n) + \frac{1}{4}h_0(n-1)$$
>
> Dùng đẳng thức nghiệm $\frac{1}{2}\lambda_i + \frac{1}{4} = \lambda_i^2$ ($i = 1, 2$), với mọi $n \ge 1$:
>
> $$h(n) = \frac{\left(\frac{1}{2}\lambda_1 + \frac{1}{4}\right)\lambda_1^n - \left(\frac{1}{2}\lambda_2 + \frac{1}{4}\right)\lambda_2^n}{\lambda_1 - \lambda_2} = \frac{\lambda_1^{n+2} - \lambda_2^{n+2}}{\lambda_1 - \lambda_2}$$
>
> Kiểm tra tại $n = 0$: $\frac{\lambda_1^2 - \lambda_2^2}{\lambda_1 - \lambda_2} = \lambda_1 + \lambda_2 = \frac{1}{2} = h(0)$ (đúng cho mọi $n \ge 0$!).
>
> **Kết luận:**
>
> $$h(n) = \frac{2}{\sqrt{5}}\left[\left(\frac{1 + \sqrt{5}}{4}\right)^{n+2} - \left(\frac{1 - \sqrt{5}}{4}\right)^{n+2}\right] u(n)$$
>
> Vì $|\lambda_1| \approx 0{,}8090 < 1$ và $|\lambda_2| \approx 0{,}3090 < 1$, nên hệ thống **ổn định**.


### Dạng 6: Tương quan chéo của các tín hiệu

#### Đề bài

**Bài tập 1-36.** Hãy tính tương quan chéo $r_{xy}(n)$ của bốn cặp dãy cho trên Hình BT 1-36 (sử dụng định nghĩa chuẩn của giáo trình: $r_{xy}(n) = \sum_{m=-\infty}^{\infty} x(m)\,y(m - n) = x(n) * y(-n)$).

> **Question #1: Tương quan chéo câu a (Hình BT 1-36a)**
>
> Tính $r_{xy}(n)$ cho hai dãy $x(n)$ và $y(n)$ dưới đây:
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 440 120" width="440" height="120">
>   <g stroke="currentColor" fill="none" stroke-width="1.4">
>     <line x1="20" y1="88" x2="195" y2="88"/>
>     <polygon points="195,88 188,84 188,92" fill="currentColor" stroke="none"/>
>     <line x1="95" y1="102" x2="95" y2="18"/>
>     <polygon points="95,18 91,25 99,25" fill="currentColor" stroke="none"/>
>     <line x1="95" y1="88" x2="95" y2="54"/>
>     <line x1="240" y1="88" x2="415" y2="88"/>
>     <polygon points="415,88 408,84 408,92" fill="currentColor" stroke="none"/>
>     <line x1="315" y1="102" x2="315" y2="18"/>
>     <polygon points="315,18 311,25 319,25" fill="currentColor" stroke="none"/>
>     <line x1="315" y1="88" x2="315" y2="34"/>
>     <line x1="345" y1="88" x2="345" y2="61"/>
>   </g>
>   <g fill="currentColor" stroke="none">
>     <circle cx="65" cy="88" r="2.2"/>
>     <circle cx="95" cy="54" r="3"/>
>     <circle cx="125" cy="88" r="2.2"/>
>     <circle cx="155" cy="88" r="2.2"/>
>     <circle cx="285" cy="88" r="2.2"/>
>     <circle cx="315" cy="34" r="3"/>
>     <circle cx="345" cy="61" r="3"/>
>     <circle cx="375" cy="88" r="2.2"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="11">
>     <text x="64" y="25">x(n)</text>
>     <text x="82" y="58">1</text>
>     <text x="58" y="103">-1</text>
>     <text x="92" y="103">0</text>
>     <text x="122" y="103">1</text>
>     <text x="192" y="103">n</text>
>     <text x="284" y="25">y(n)</text>
>     <text x="302" y="38">2</text>
>     <text x="302" y="65">1</text>
>     <text x="278" y="103">-1</text>
>     <text x="312" y="103">0</text>
>     <text x="342" y="103">1</text>
>     <text x="412" y="103">n</text>
>   </g>
> </svg>

> **Answer #1: Tương quan chéo câu a (Hình BT 1-36a)**
>
> Từ đồ thị ta có:
>
> $$x(n) = \delta(n), \qquad y(n) = 2\delta(n) + \delta(n-1)$$
>
> Áp dụng định nghĩa $r_{xy}(n) = \sum_{m=-\infty}^{\infty} x(m)\,y(m - n)$ (chỉ có $m = 0$ khác $0$):
>
> $$r_{xy}(n) = x(0)\,y(-n) = y(-n) = 2\delta(-n) + \delta(-n-1) = 2\delta(n) + \delta(n+1)$$
>
> Vậy $r_{xy}(n) = \{1, 2\}$ tại $n = -1, 0$ (và bằng $0$ với $n$ còn lại).

> **Question #2: Tương quan chéo câu b (Hình BT 1-36b)**
>
> Tính $r_{xy}(n)$ cho hai dãy $x(n)$ và $y(n)$ dưới đây:
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 440 120" width="440" height="120">
>   <g stroke="currentColor" fill="none" stroke-width="1.4">
>     <line x1="20" y1="88" x2="195" y2="88"/>
>     <polygon points="195,88 188,84 188,92" fill="currentColor" stroke="none"/>
>     <line x1="95" y1="102" x2="95" y2="18"/>
>     <polygon points="95,18 91,25 99,25" fill="currentColor" stroke="none"/>
>     <line x1="95" y1="54" x2="125" y2="54" stroke-dasharray="4,3" stroke-width="1"/>
>     <line x1="125" y1="88" x2="125" y2="54"/>
>     <line x1="240" y1="88" x2="415" y2="88"/>
>     <polygon points="415,88 408,84 408,92" fill="currentColor" stroke="none"/>
>     <line x1="315" y1="102" x2="315" y2="18"/>
>     <polygon points="315,18 311,25 319,25" fill="currentColor" stroke="none"/>
>     <line x1="315" y1="88" x2="315" y2="34"/>
>     <line x1="345" y1="88" x2="345" y2="61"/>
>   </g>
>   <g fill="currentColor" stroke="none">
>     <circle cx="65" cy="88" r="2.2"/>
>     <circle cx="95" cy="88" r="2.2"/>
>     <circle cx="125" cy="54" r="3"/>
>     <circle cx="155" cy="88" r="2.2"/>
>     <circle cx="285" cy="88" r="2.2"/>
>     <circle cx="315" cy="34" r="3"/>
>     <circle cx="345" cy="61" r="3"/>
>     <circle cx="375" cy="88" r="2.2"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="11">
>     <text x="64" y="25">x(n)</text>
>     <text x="82" y="58">1</text>
>     <text x="58" y="103">-1</text>
>     <text x="92" y="103">0</text>
>     <text x="122" y="103">1</text>
>     <text x="192" y="103">n</text>
>     <text x="284" y="25">y(n)</text>
>     <text x="302" y="38">2</text>
>     <text x="302" y="65">1</text>
>     <text x="278" y="103">-1</text>
>     <text x="312" y="103">0</text>
>     <text x="342" y="103">1</text>
>     <text x="412" y="103">n</text>
>   </g>
> </svg>

> **Answer #2: Tương quan chéo câu b (Hình BT 1-36b)**
>
> Từ đồ thị ta có:
>
> $$x(n) = \delta(n - 1), \qquad y(n) = 2\delta(n) + \delta(n-1)$$
>
> Trong tổng $r_{xy}(n) = \sum_{m=-\infty}^{\infty} x(m)\,y(m - n)$, chỉ có $m = 1$ khác $0$:
>
> $$r_{xy}(n) = x(1)\,y(1 - n) = 2\delta(1 - n) + \delta(-n) = \delta(n) + 2\delta(n - 1)$$
>
> Vậy $r_{xy}(n) = \{1, 2\}$ tại $n = 0, 1$ (và bằng $0$ với $n$ còn lại).

> **Question #3: Tương quan chéo câu c (Hình BT 1-36c)**
>
> Tính $r_{xy}(n)$ cho hai dãy $x(n)$ và $y(n)$ dưới đây:
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 440 135" width="440" height="135">
>   <g stroke="currentColor" fill="none" stroke-width="1.4">
>     <line x1="20" y1="78" x2="195" y2="78"/>
>     <polygon points="195,78 188,74 188,82" fill="currentColor" stroke="none"/>
>     <line x1="85" y1="122" x2="85" y2="15"/>
>     <polygon points="85,15 81,22 89,22" fill="currentColor" stroke="none"/>
>     <line x1="85" y1="78" x2="85" y2="28"/>
>     <line x1="115" y1="78" x2="115" y2="103"/>
>     <line x1="240" y1="78" x2="415" y2="78"/>
>     <polygon points="415,78 408,74 408,82" fill="currentColor" stroke="none"/>
>     <line x1="305" y1="122" x2="305" y2="15"/>
>     <polygon points="305,15 301,22 309,22" fill="currentColor" stroke="none"/>
>     <line x1="305" y1="78" x2="305" y2="103"/>
>     <line x1="335" y1="78" x2="335" y2="28"/>
>     <line x1="365" y1="78" x2="365" y2="53"/>
>   </g>
>   <g fill="currentColor" stroke="none">
>     <circle cx="55" cy="78" r="2.2"/>
>     <circle cx="85" cy="28" r="3"/>
>     <circle cx="115" cy="103" r="3"/>
>     <circle cx="145" cy="78" r="2.2"/>
>     <circle cx="275" cy="78" r="2.2"/>
>     <circle cx="305" cy="103" r="3"/>
>     <circle cx="335" cy="28" r="3"/>
>     <circle cx="365" cy="53" r="3"/>
>     <circle cx="395" cy="78" r="2.2"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="11">
>     <text x="54" y="23">x(n)</text>
>     <text x="72" y="32">2</text>
>     <text x="67" y="107">-1</text>
>     <text x="74" y="93">0</text>
>     <text x="112" y="72">1</text>
>     <text x="192" y="93">n</text>
>     <text x="274" y="23">y(n)</text>
>     <text x="292" y="32">2</text>
>     <text x="292" y="57">1</text>
>     <text x="287" y="107">-1</text>
>     <text x="294" y="93">0</text>
>     <text x="332" y="93">1</text>
>     <text x="362" y="93">2</text>
>     <text x="412" y="93">n</text>
>   </g>
> </svg>

> **Answer #3: Tương quan chéo câu c (Hình BT 1-36c)**
>
> Từ đồ thị ta có:
>
> $$x(n) = 2\delta(n) - \delta(n - 1), \qquad y(n) = -\delta(n) + 2\delta(n - 1) + \delta(n - 2)$$
>
> Đảo ngược $y(n)$: $y(-n) = \delta(n+2) + 2\delta(n+1) - \delta(n)$. Áp dụng $r_{xy}(n) = x(n) * y(-n) = 2y(-n) - y(1-n)$:
>
> | $n$ | $-2$ | $-1$ | $0$ | $1$ |
> |---|---|---|---|---|
> | $2y(-n)$ | $2$ | $4$ | $-2$ | $0$ |
> | $-y(1-n)$ | $0$ | $-1$ | $-2$ | $1$ |
> | $r_{xy}(n)$ | $2$ | $3$ | $-4$ | $1$ |
>
> Vậy $r_{xy}(n) = \{2, 3, -4, 1\}$ tại $n = -2, -1, 0, 1$ (và bằng $0$ với $n$ còn lại).

> **Question #4: Tương quan chéo câu d (Hình BT 1-36d)**
>
> Tính $r_{xy}(n)$ cho hai dãy $x(n)$ và $y(n)$ dưới đây (chú ý $x(0) = 0$ và $y(0) = 0$):
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 440 125" width="440" height="125">
>   <g stroke="currentColor" fill="none" stroke-width="1.4">
>     <line x1="20" y1="90" x2="200" y2="90"/>
>     <polygon points="200,90 193,86 193,94" fill="currentColor" stroke="none"/>
>     <line x1="65" y1="104" x2="65" y2="18"/>
>     <polygon points="65,18 61,25 69,25" fill="currentColor" stroke="none"/>
>     <line x1="95" y1="90" x2="95" y2="56"/>
>     <line x1="125" y1="90" x2="125" y2="56"/>
>     <line x1="155" y1="90" x2="155" y2="56"/>
>     <line x1="240" y1="90" x2="420" y2="90"/>
>     <polygon points="420,90 413,86 413,94" fill="currentColor" stroke="none"/>
>     <line x1="305" y1="104" x2="305" y2="18"/>
>     <polygon points="305,18 301,25 309,25" fill="currentColor" stroke="none"/>
>     <line x1="275" y1="90" x2="275" y2="62"/>
>     <line x1="335" y1="90" x2="335" y2="34"/>
>     <line x1="365" y1="90" x2="365" y2="62"/>
>   </g>
>   <g fill="currentColor" stroke="none">
>     <circle cx="35" cy="90" r="2.2"/>
>     <circle cx="65" cy="90" r="2.2"/>
>     <circle cx="95" cy="56" r="3"/>
>     <circle cx="125" cy="56" r="3"/>
>     <circle cx="155" cy="56" r="3"/>
>     <circle cx="245" cy="90" r="2.2"/>
>     <circle cx="275" cy="62" r="3"/>
>     <circle cx="305" cy="90" r="2.2"/>
>     <circle cx="335" cy="34" r="3"/>
>     <circle cx="365" cy="62" r="3"/>
>     <circle cx="395" cy="90" r="2.2"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="11">
>     <text x="34" y="25">x(n)</text>
>     <text x="52" y="60">1</text>
>     <text x="167" y="65">. . .</text>
>     <text x="62" y="105">0</text>
>     <text x="92" y="105">1</text>
>     <text x="122" y="105">2</text>
>     <text x="152" y="105">3</text>
>     <text x="197" y="105">n</text>
>     <text x="274" y="25">y(n)</text>
>     <text x="292" y="38">2</text>
>     <text x="292" y="66">1</text>
>     <text x="268" y="105">-1</text>
>     <text x="302" y="105">0</text>
>     <text x="332" y="105">1</text>
>     <text x="362" y="105">2</text>
>     <text x="417" y="105">n</text>
>   </g>
> </svg>

> **Answer #4: Tương quan chéo câu d (Hình BT 1-36d)**
>
> Từ đồ thị ta có:
>
> $$x(n) = u(n - 1), \qquad y(n) = \delta(n + 1) + 2\delta(n - 1) + \delta(n - 2)$$
>
> Đổi biến $k = m - n$ (suy ra $m = k + n$) trong định nghĩa tương quan chéo:
>
> $$r_{xy}(n) = \sum_{k=-\infty}^{\infty} y(k)\,x(k + n) = u(n - 2) + 2u(n) + u(n + 1)$$
>
> Xét từng miền giá trị của $n$:
>
> - $n \le -2$: $r_{xy}(n) = 0$.
> - $n = -1$: chỉ $u(0) = 1 \implies r_{xy}(-1) = 1$.
> - $n = 0$: $u(0) = u(1) = 1 \implies r_{xy}(0) = 2 + 1 = 3$.
> - $n = 1$: $u(1) = u(2) = 1 \implies r_{xy}(1) = 2 + 1 = 3$.
> - $n \ge 2$: cả ba hàm $u$ đều bằng $1 \implies r_{xy}(n) = 1 + 2 + 1 = 4$.
>
> Vậy:
>
> $$r_{xy}(n) = \begin{cases} 0 & n \le -2 \\ 1 & n = -1 \\ 3 & n = 0, 1 \\ 4 & n \ge 2 \end{cases}$$

#### Đề bài

**Bài tập 1-37.** Hãy tính tương quan chéo của hai dãy sau đây và cho nhận xét:

$$x_1(n) = \{1, 2, 3, 1, 1\} \quad (\text{gốc } n = 0 \text{ tại phần tử đầu } 1)$$

$$x_2(n) = \{1, 1, 1, 2, 3\} \quad (\text{gốc } n = 0 \text{ tại phần tử đầu } 1)$$

> **Question #1: Tính tương quan chéo $r_{x_1 x_2}(n)$**
>
> Tính đầy đủ các giá trị $r_{x_1 x_2}(n) = \sum_{m=-\infty}^{\infty} x_1(m)\,x_2(m - n)$ cho mọi $n \in [-4, 4]$.

> **Answer #1: Tính tương quan chéo $r_{x_1 x_2}(n)$**
>
> Hai dãy đều khác $0$ trên $[0, 4]$ nên $r_{x_1 x_2}(n)$ chỉ khác $0$ trên $[-4, 4]$. Tính trực tiếp từng độ trễ $n$:
>
> - $n = -4$: $1\cdot 3 = 3$
> - $n = -3$: $1\cdot 2 + 2\cdot 3 = 8$
> - $n = -2$: $1\cdot 1 + 2\cdot 2 + 3\cdot 3 = 14$
> - $n = -1$: $1\cdot 1 + 2\cdot 1 + 3\cdot 2 + 1\cdot 3 = 12$
> - $n = 0$: $1\cdot 1 + 2\cdot 1 + 3\cdot 1 + 1\cdot 2 + 1\cdot 3 = 11$
> - $n = 1$: $2\cdot 1 + 3\cdot 1 + 1\cdot 1 + 1\cdot 2 = 8$
> - $n = 2$: $3\cdot 1 + 1\cdot 1 + 1\cdot 1 = 5$
> - $n = 3$: $1\cdot 1 + 1\cdot 1 = 2$
> - $n = 4$: $1\cdot 1 = 1$
>
> Bảng kết quả:
>
> | $n$ | $-4$ | $-3$ | $-2$ | $-1$ | $0$ | $1$ | $2$ | $3$ | $4$ |
> |---|---|---|---|---|---|---|---|---|---|
> | $r_{x_1 x_2}(n)$ | $3$ | $8$ | $14$ | $12$ | $11$ | $8$ | $5$ | $2$ | $1$ |
>
> (và bằng $0$ với mọi $n$ ngoài đoạn $[-4, 4]$.)

> **Question #2: Nhận xét ý nghĩa cực đại của $r_{x_1 x_2}(n)$**
>
> Dựa vào kết quả $r_{x_1 x_2}(n)$ vừa tính, hãy nêu nhận xét về độ tương đồng và độ lệch pha giữa $x_1(n)$ và $x_2(n)$.

> **Answer #2: Nhận xét ý nghĩa cực đại của $r_{x_1 x_2}(n)$**
>
> - Hàm tương quan chéo $r_{x_1 x_2}(n)$ đạt **cực đại bằng $14$ tại $n = -2$** (không phải tại $n = 0$ như hàm tự tương quan).
> - Ý nghĩa vật lý: hai dãy có chung cụm giá trị đặc trưng $\{1, 2, 3\}$; trong $x_1(n)$ cụm này nằm ở $n = 0, 1, 2$, còn trong $x_2(n)$ cụm này nằm ở $n = 2, 3, 4$ (tức là $x_2$ bị **trễ $2$ mẫu** so với $x_1$).
> - Khi thay $n = -2$ vào $x_2(m - n) = x_2(m + 2)$, ta dịch $x_2$ sang trái $2$ mẫu để hai cụm $\{1, 2, 3\}$ trùng khít lên nhau, tạo ra độ tương quan lớn nhất ($1^2 + 2^2 + 3^2 = 14$).
