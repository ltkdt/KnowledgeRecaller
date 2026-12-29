# Xử lý tín hiệu số

## Chương 2: Biểu diễn hệ thống và tín hiệu rời rạc trong miền Z

### Dạng 1: Biến đổi Z thuận, miền hội tụ, cực và không

#### Đề bài

**Bài tập 2.1.** Hãy tìm biến đổi $Z$ hai phía và miền hội tụ của dãy sau đây:

$$x(n) = \left(\frac{3}{4}\right)^{-|n|} \qquad \text{với mọi } n$$

> **Question #1: Biến đổi $Z$ hai phía và miền hội tụ của $x(n) = (3/4)^{-|n|}$**
>
> Tìm biến đổi $Z$ hai phía $X(Z)$ và miền hội tụ $RC[X(Z)]$ của $x(n) = \left(\frac{3}{4}\right)^{-|n|}$.

> **Answer #1: Biến đổi $Z$ hai phía và miền hội tụ của $x(n) = (3/4)^{-|n|}$**
>
> Viết lại tín hiệu:
>
> $$x(n) = \left(\frac{3}{4}\right)^{-|n|} = \left(\frac{4}{3}\right)^{|n|} = \begin{cases} \left(\dfrac{4}{3}\right)^n & n \ge 0 \\ \left(\dfrac{4}{3}\right)^{-n} & n < 0 \end{cases}$$
>
> Tách biến đổi $Z$ hai phía thành hai nhánh:
>
> $$X(Z) = \sum_{n=0}^{\infty} \left(\frac{4}{3}Z^{-1}\right)^n + \sum_{n=-\infty}^{-1} \left(\frac{4}{3}\right)^{-n} Z^{-n}$$
>
> - **Nhánh phải ($n \ge 0$):** hội tụ khi $\left|\frac{4}{3}Z^{-1}\right| < 1 \iff |Z| > \frac{4}{3}$.
> - **Nhánh trái ($n \le -1$):** đặt $m = -n$ ($m \ge 1$), tổng là $\sum_{m=1}^{\infty}\left(\frac{4}{3}Z\right)^m$, hội tụ khi $\left|\frac{4}{3}Z\right| < 1 \iff |Z| < \frac{3}{4}$.
>
> Giao hai miền hội tụ:
>
> $$\left\{|Z| > \frac{4}{3}\right\} \cap \left\{|Z| < \frac{3}{4}\right\} = \emptyset$$
>
> **Kết luận:** Miền hội tụ rỗng nên **biến đổi $Z$ hai phía không tồn tại**. *(Lưu ý: nếu đề là $x(n) = \left(\frac{3}{4}\right)^{|n|}$ thì mới hội tụ trên hình vành khăn $\frac{3}{4} < |Z| < \frac{4}{3}$.)*

#### Đề bài

**Bài tập 2.2.** Cho dãy:

$$x(n) = u(n) - u(-n - 1)$$

Hãy tìm biến đổi $Z$ hai phía $X(Z)$, biến đổi $Z$ một phía $X^1(Z)$ và miền hội tụ của $X^1(Z)$.

> **Question #1: Biến đổi $Z$ hai phía $X(Z)$ của $x(n) = u(n) - u(-n-1)$**
>
> Biến đổi $Z$ hai phía của $x(n) = u(n) - u(-n-1)$ có tồn tại không? Chứng minh.

> **Answer #1: Biến đổi $Z$ hai phía $X(Z)$ của $x(n) = u(n) - u(-n-1)$**
>
> Viết lại tín hiệu (dãy dấu $\text{Sgn}(n)$ với $\text{Sgn}(0) = 1$):
>
> $$x(n) = \begin{cases} 1 & n \ge 0 \\ -1 & n \le -1 \end{cases}$$
>
> Tách hai nhánh của biến đổi $Z$ hai phía:
>
> - **Nhánh phải:** $\sum_{n=0}^{\infty} Z^{-n}$ hội tụ khi $|Z| > 1$.
> - **Nhánh trái:** $-\sum_{n=-\infty}^{-1} Z^{-n} = -\sum_{m=1}^{\infty} Z^m$ hội tụ khi $|Z| < 1$.
>
> Giao hai miền hội tụ: $\{|Z| > 1\} \cap \{|Z| < 1\} = \emptyset$.
>
> **Kết luận:** Biến đổi $Z$ hai phía **$X(Z)$ không tồn tại**.

> **Question #2: Biến đổi $Z$ một phía $X^1(Z)$ và miền hội tụ**
>
> Tính biến đổi $Z$ một phía $X^1(Z)$ và xác định miền hội tụ của nó cho $x(n) = u(n) - u(-n-1)$.

> **Answer #2: Biến đổi $Z$ một phía $X^1(Z)$ và miền hội tụ**
>
> Biến đổi $Z$ một phía chỉ lấy tổng từ $n = 0$ đến $+\infty$:
>
> $$X^1(Z) = \sum_{n=0}^{\infty} x(n)\,Z^{-n} = \sum_{n=0}^{\infty} 1\cdot Z^{-n} = \frac{1}{1 - Z^{-1}} = \frac{Z}{Z - 1}$$
>
> Điều kiện hội tụ của cấp số nhân: $|Z^{-1}| < 1 \iff |Z| > 1$.
>
> **Kết luận:** $X^1(Z) = \dfrac{Z}{Z - 1}$ với miền hội tụ $|Z| > 1$.

#### Đề bài

**Bài tập 2.3.** Giả sử $X(Z)$ là hàm hữu tỷ có dạng:

$$X(Z) = \frac{N(Z)}{D(Z)}, \qquad N(Z) = \sum_{r=0}^{M} b_r Z^{-r}, \qquad D(Z) = \sum_{k=0}^{N} a_k Z^{-k}$$

(giả sử $b_0 \ne 0$, $a_0 \ne 0$). Hãy biểu diễn $X(Z)$ dưới dạng cực và không theo cả $Z^{-1}$ lẫn $Z$.

> **Question #1: Biểu diễn hàm hữu tỷ $X(Z)$ theo cực và không**
>
> Viết dạng phân tích cực – không của $X(Z)$ theo $Z^{-1}$ và theo $Z$, đồng thời nêu số điểm cực/không tại gốc tọa độ $Z = 0$.

> **Answer #1: Biểu diễn hàm hữu tỷ $X(Z)$ theo cực và không**
>
> **1. Dạng theo $Z^{-1}$:** đưa $b_0$ và $a_0$ ra ngoài rồi phân tích hai đa thức theo biến $Z^{-1}$ thành nhân tử với $M$ điểm không $Z_{0r}$ và $N$ điểm cực $Z_{pk}$:
>
> $$X(Z) = \frac{b_0}{a_0}\,\frac{1 + \sum_{r=1}^{M}\frac{b_r}{b_0}Z^{-r}}{1 + \sum_{k=1}^{N}\frac{a_k}{a_0}Z^{-k}} = \frac{b_0}{a_0}\,\frac{\prod_{r=1}^{M} \left(1 - Z_{0r} Z^{-1}\right)}{\prod_{k=1}^{N} \left(1 - Z_{pk} Z^{-1}\right)}$$
>
> **2. Dạng theo $Z$:** nhân cả tử và mẫu với $Z^{\max(M,N)}$ (hay thay $1 - \alpha Z^{-1} = Z^{-1}(Z - \alpha)$):
>
> $$X(Z) = \frac{b_0}{a_0}\,Z^{N - M}\,\frac{\prod_{r=1}^{M} (Z - Z_{0r})}{\prod_{k=1}^{N} (Z - Z_{pk})}$$
>
> Nhận xét về gốc tọa độ $Z = 0$:
>
> - Nếu $N > M$: có thêm $N - M$ **điểm không** tại $Z = 0$.
> - Nếu $M > N$: có thêm $M - N$ **điểm cực** tại $Z = 0$.
> - Nếu $N = M$: không có cực/không bổ sung tại $Z = 0$.

#### Đề bài

**Bài tập 2.4.** Cho dãy $x(n) = 2^n\,\text{rect}_3(n)$. Hãy tìm $X(Z)$, miền hội tụ, các cực và các không.

> **Question #1: Biến đổi $Z$, miền hội tụ, cực và không của $2^n\,\text{rect}_3(n)$**
>
> Tính $X(Z)$ và xác định $RC[X(Z)]$, các điểm cực $Z_{pk}$ và các điểm không $Z_{0r}$ của $x(n) = 2^n\,\text{rect}_3(n)$.

> **Answer #1: Biến đổi $Z$, miền hội tụ, cực và không của $2^n\,\text{rect}_3(n)$**
>
> Vì $\text{rect}_3(n) = 1$ với $n = 0, 1, 2$ và bằng $0$ ở ngoài:
>
> $$X(Z) = \sum_{n=0}^{2} 2^n Z^{-n} = 1 + 2Z^{-1} + 4Z^{-2} = \frac{1 - 8Z^{-3}}{1 - 2Z^{-1}} = \frac{Z^2 + 2Z + 4}{Z^2}$$
>
> - **Miền hội tụ:** tổng hữu hạn chỉ không xác định tại $Z = 0$, nên $RC[X(Z)]: |Z| > 0$ (toàn mặt phẳng $Z$ trừ $Z = 0$; lưu ý tại $Z = \infty$ vẫn hội tụ về $1$).
> - **Điểm cực:** nghiệm của $Z^2 = 0 \implies$ cực kép $Z_{p1,2} = 0$.
> - **Điểm không:** nghiệm của $Z^2 + 2Z + 4 = 0$:
>
> $$Z_{01,2} = -1 \pm j\sqrt{3} = 2\,e^{\pm j 2\pi/3}$$

#### Đề bài

**Bài tập 2.5.** Cho hai dãy:

- a) $x(n) = \begin{cases} e^{j\omega} & n \ge 0 \\ 0 & n < 0 \end{cases}$ ($\omega$: tham số)
- b) $x(n) = \begin{cases} n\,e^{-an} & n \ge 0 \\ 0 & n < 0 \end{cases}$ ($a$: hằng số)

Hãy tìm $X(Z)$, miền hội tụ, các cực và các không.

> **Question #1: Câu a ($x(n) = e^{j\omega} u(n)$ và lưu ý trường hợp $e^{j\omega n} u(n)$)**
>
> Tìm $X(Z)$, miền hội tụ, cực và không cho câu a (xét theo đúng chữ in và ghi chú lỗi in thiếu $n$).

> **Answer #1: Câu a ($x(n) = e^{j\omega} u(n)$ và lưu ý trường hợp $e^{j\omega n} u(n)$)**
>
> **Theo đúng chữ in ($e^{j\omega}$ là hằng số theo $n$):**
>
> $$X(Z) = \sum_{n=0}^{\infty} e^{j\omega} Z^{-n} = \frac{e^{j\omega}}{1 - Z^{-1}} = \frac{e^{j\omega} Z}{Z - 1}$$
>
> - Miền hội tụ: $|Z| > 1$.
> - Điểm cực: $Z_{p1} = 1$.
> - Điểm không: $Z_{01} = 0$.
>
> **Lưu ý lỗi in thường gặp:** sách rất có thể thiếu chữ $n$ trên mũ, tức là $x(n) = e^{j\omega n} u(n)$. Khi đó:
>
> $$X(Z) = \sum_{n=0}^{\infty} \left(e^{j\omega} Z^{-1}\right)^n = \frac{1}{1 - e^{j\omega} Z^{-1}} = \frac{Z}{Z - e^{j\omega}}$$
>
> - Miền hội tụ: $|e^{j\omega} Z^{-1}| < 1 \iff |Z| > 1$.
> - Điểm cực: $Z_{p1} = e^{j\omega}$ (nằm trên vòng tròn đơn vị).
> - Điểm không: $Z_{01} = 0$.

> **Question #2: Câu b ($x(n) = n\,e^{-an} u(n)$)**
>
> Tìm $X(Z)$, miền hội tụ, cực và không của $x(n) = n\,e^{-an} u(n)$.

> **Answer #2: Câu b ($x(n) = n\,e^{-an} u(n)$)**
>
> Xuất phát từ cặp biến đổi $e^{-an} u(n) \leftrightarrow \dfrac{1}{1 - e^{-a}Z^{-1}} = \dfrac{Z}{Z - e^{-a}}$ với $|Z| > |e^{-a}|$.
>
> Áp dụng tính chất đạo hàm trong miền $Z$: $n\,x_0(n) \leftrightarrow -Z\dfrac{dX_0(Z)}{dZ}$:
>
> $$X(Z) = -Z\,\frac{d}{dZ}\left(\frac{Z}{Z - e^{-a}}\right) = -Z\,\frac{(Z - e^{-a}) - Z}{(Z - e^{-a})^2} = \frac{e^{-a} Z}{(Z - e^{-a})^2} = \frac{e^{-a} Z^{-1}}{(1 - e^{-a} Z^{-1})^2}$$
>
> - **Miền hội tụ:** $|Z| > |e^{-a}|$.
> - **Điểm cực:** cực kép $Z_{p1,2} = e^{-a}$.
> - **Điểm không:** $Z_{01} = 0$ (và một điểm không tại $Z = \infty$).

#### Đề bài

**Bài tập 2.6.** Cho hai dãy:

- a) $x(n) = a^n\,u(-n)$
- b) $x(n) = -a^n\,u(-n - 1)$

Hãy tìm $X(Z)$, miền hội tụ, các cực và các không.

> **Question #1: Câu a ($x(n) = a^n u(-n)$)**
>
> Tìm $X(Z)$, miền hội tụ, cực và không của $x(n) = a^n u(-n)$.

> **Answer #1: Câu a ($x(n) = a^n u(-n)$)**
>
> Vì $u(-n) = 1$ với $n \le 0$, đặt $m = -n$ ($m \ge 0$):
>
> $$X(Z) = \sum_{n=-\infty}^{0} a^n Z^{-n} = \sum_{m=0}^{\infty} \left(a^{-1}Z\right)^m$$
>
> Cấp số nhân hội tụ khi $|a^{-1}Z| < 1 \iff |Z| < |a|$:
>
> $$X(Z) = \frac{1}{1 - a^{-1}Z} = \frac{-a}{Z - a} = \frac{-a Z^{-1}}{1 - a Z^{-1}}$$
>
> - **Miền hội tụ:** $|Z| < |a|$.
> - **Điểm cực:** $Z_{p1} = a$.
> - **Điểm không:** không có điểm không hữu hạn ($Z_0 = \infty$).

> **Question #2: Câu b ($x(n) = -a^n u(-n-1)$)**
>
> Tìm $X(Z)$, miền hội tụ, cực và không của $x(n) = -a^n u(-n-1)$.

> **Answer #2: Câu b ($x(n) = -a^n u(-n-1)$)**
>
> Vì $u(-n-1) = 1$ với $n \le -1$, đặt $m = -n$ ($m \ge 1$):
>
> $$X(Z) = -\sum_{m=1}^{\infty} \left(a^{-1}Z\right)^m = -\frac{a^{-1}Z}{1 - a^{-1}Z} = \frac{Z}{Z - a} = \frac{1}{1 - a Z^{-1}}$$
>
> - **Miền hội tụ:** $|Z| < |a|$.
> - **Điểm cực:** $Z_{p1} = a$.
> - **Điểm không:** $Z_{01} = 0$.

#### Đề bài

**Bài tập 2.7.** Hãy tìm $X(Z)$, miền hội tụ, các cực và các không của dãy sau đây:

$$x(n) = \begin{cases} n(n-1)\dots(n-m+1)\,a^{n-m} & n \ge 0,\; m < n \\ 0 & n < 0 \end{cases}$$

> **Question #1: Biến đổi $Z$ của dãy $n(n-1)\dots(n-m+1)a^{n-m}$**
>
> Tìm $X(Z)$, miền hội tụ, cực và không của dãy đã cho (bằng cách đạo hàm $m$ lần theo tham số $a$).

> **Answer #1: Biến đổi $Z$ của dãy $n(n-1)\dots(n-m+1)a^{n-m}$**
>
> Xuất phát từ chuỗi cơ bản (hội tụ với $|Z| > |a|$):
>
> $$\sum_{n=0}^{\infty} a^n Z^{-n} = \frac{1}{1 - a Z^{-1}}$$
>
> Lấy đạo hàm $m$ lần theo tham số $a$ cả hai vế. Với vế trái, các số hạng $0 \le n \le m - 1$ đều có đạo hàm bằng $0$, chỉ còn lại $n \ge m$:
>
> $$\frac{\partial^m}{\partial a^m}\left(\sum_{n=0}^{\infty} a^n Z^{-n}\right) = \sum_{n=m}^{\infty} n(n-1)\dots(n-m+1)\,a^{n-m} Z^{-n}$$
>
> Với vế phải, đạo hàm $m$ lần của $(1 - a Z^{-1})^{-1}$ theo $a$ là:
>
> $$\frac{\partial^m}{\partial a^m}\left[(1 - a Z^{-1})^{-1}\right] = \frac{m!\,Z^{-m}}{(1 - a Z^{-1})^{m+1}} = \frac{m!\,Z}{(Z - a)^{m+1}}$$
>
> Vậy theo dạng chuẩn ($n \ge m$, vì tích tự bằng $0$ khi $0 \le n < m$):
>
> $$X(Z) = \frac{m!\,Z^{-m}}{(1 - a Z^{-1})^{m+1}} = \frac{m!\,Z}{(Z - a)^{m+1}}$$
>
> - **Miền hội tụ:** $|Z| > |a|$.
> - **Điểm cực:** cực bội $m + 1$ tại $Z_p = a$.
> - **Điểm không:** $Z_0 = 0$ (và $m$ điểm không tại $Z = \infty$).
>
> *(Ghi chú: nếu hiểu điều kiện $m < n$ một cách chặt — tức loại bỏ riêng mẫu $n = m$ có giá trị $m!$ — thì trừ thêm số hạng $m!\,Z^{-m}$, được $X(Z) = \dfrac{m!\,Z^{-m}}{(1 - a Z^{-1})^{m+1}} - m!\,Z^{-m}$ với cùng $RC: |Z| > |a|$.)*

#### Đề bài

**Bài tập 2.8.** Cho đáp ứng xung của hệ thống nhân quả sau (với $\sin b \ne 0$):

$$h(n) = \frac{\gamma^n \sin[(n+1)b]}{\sin b}\,u(n)$$

Hãy tính $H(Z)$, $RC[H(Z)]$, $Z_{pk}$ và $Z_{0r}$.

> **Question #1: Biến đổi $Z$, miền hội tụ, cực và không của $h(n) = \frac{\gamma^n \sin[(n+1)b]}{\sin b} u(n)$**
>
> Tìm $H(Z)$, miền hội tụ, các cực $Z_{pk}$ và các không $Z_{0r}$.

> **Answer #1: Biến đổi $Z$, miền hội tụ, cực và không của $h(n) = \frac{\gamma^n \sin[(n+1)b]}{\sin b} u(n)$**
>
> Áp dụng công thức Euler cho $\sin[(n+1)b]$:
>
> $$h(n) = \frac{1}{2j\sin b}\left[\gamma^n e^{jb}\left(e^{jb}\right)^n - \gamma^n e^{-jb}\left(e^{-jb}\right)^n\right] u(n)$$
>
> Lấy biến đổi $Z$ từng số hạng (cả hai đều hội tụ khi $|Z| > |\gamma|$):
>
> $$H(Z) = \frac{1}{2j\sin b}\left[\frac{e^{jb}}{1 - \gamma e^{jb} Z^{-1}} - \frac{e^{-jb}}{1 - \gamma e^{-jb} Z^{-1}}\right]$$
>
> Quy đồng mẫu số:
>
> - Tử số: $e^{jb}(1 - \gamma e^{-jb}Z^{-1}) - e^{-jb}(1 - \gamma e^{jb}Z^{-1}) = e^{jb} - e^{-jb} = 2j\sin b$ (hai số hạng chứa $Z^{-1}$ triệt tiêu!).
> - Mẫu số: $1 - \gamma(e^{jb} + e^{-jb})Z^{-1} + \gamma^2 Z^{-2} = 1 - 2\gamma\cos(b)\,Z^{-1} + \gamma^2 Z^{-2}$.
>
> Rút gọn $2j\sin b$:
>
> $$H(Z) = \frac{1}{1 - 2\gamma\cos(b)\,Z^{-1} + \gamma^2 Z^{-2}} = \frac{Z^2}{Z^2 - 2\gamma\cos(b)\,Z + \gamma^2}$$
>
> - **Miền hội tụ:** $RC[H(Z)]: |Z| > |\gamma|$.
> - **Điểm cực:** $Z_{p1} = \gamma e^{jb}$, $Z_{p2} = \gamma e^{-jb}$.
> - **Điểm không:** không kép $Z_{01} = Z_{02} = 0$.

#### Đề bài

**Bài tập 2.9.** Cho hai dãy:

- a) $x_1(n) = \text{rect}_N(n)$
- b) $x_2(n) = n_0\,\text{rect}_N(n)$

Hãy tính biến đổi $Z$ ($ZT$) của chúng và miền hội tụ.

> **Question #1: Câu a ($x_1(n) = \text{rect}_N(n)$)**
>
> Tìm $X_1(Z)$ và miền hội tụ của dãy chữ nhật $\text{rect}_N(n)$.

> **Answer #1: Câu a ($x_1(n) = \text{rect}_N(n)$)**
>
> Vì $\text{rect}_N(n) = 1$ với $0 \le n \le N - 1$:
>
> $$X_1(Z) = \sum_{n=0}^{N-1} Z^{-n} = \frac{1 - Z^{-N}}{1 - Z^{-1}} = \frac{Z^N - 1}{Z^{N-1}(Z - 1)}$$
>
> *(Lưu ý: tại $Z = 1$ là điểm khử được, $X_1(1) = N$.)*
>
> - **Miền hội tụ:** $|Z| > 0$ (toàn mặt phẳng $Z$ trừ gốc $Z = 0$).

> **Question #2: Câu b ($x_2(n) = n_0\,\text{rect}_N(n)$)**
>
> Tìm $X_2(Z)$ và miền hội tụ của $x_2(n) = n_0\,\text{rect}_N(n)$ (kèm ghi chú nếu đề định in $n\,\text{rect}_N(n)$).

> **Answer #2: Câu b ($x_2(n) = n_0\,\text{rect}_N(n)$)**
>
> **Theo đúng chữ in ($n_0$ là hằng số):** dùng tính tuyến tính:
>
> $$X_2(Z) = n_0\,X_1(Z) = n_0\,\frac{1 - Z^{-N}}{1 - Z^{-1}} = n_0\,\frac{Z^N - 1}{Z^{N-1}(Z - 1)}$$
>
> Miền hội tụ: $|Z| > 0$.
>
> *(Lưu ý: nếu đề định in $x_2(n) = n\,\text{rect}_N(n)$, áp dụng tính chất $-Z\dfrac{dX_1(Z)}{dZ}$:)*
>
> $$ZT\left[n\,\text{rect}_N(n)\right] = -Z\,\frac{d}{dZ}\left(\frac{1 - Z^{-N}}{1 - Z^{-1}}\right) = \frac{Z^{-1} - N Z^{-N} + (N - 1)Z^{-(N+1)}}{(1 - Z^{-1})^2}, \quad |Z| > 0$$

#### Đề bài

**Bài tập 2.10.** Cho dãy:

$$x(n) = \begin{cases} a^n & n \ge 0 \\ -b^n & n < 0 \end{cases}$$

Tính $X(Z)$, $RC[X(Z)]$, $Z_{pk}$, $Z_{0r}$ và lập luận trong các trường hợp $|a| = |b|$ và $|a| \ne |b|$.

> **Question #1: Tính $X(Z)$, các cực và các không**
>
> Biến đổi $Z$ hai phía $X(Z)$ của $x(n)$ (khi tồn tại) có biểu thức, các điểm cực $Z_{pk}$ và các điểm không $Z_{0r}$ như thế nào?

> **Answer #1: Tính $X(Z)$, các cực và các không**
>
> Tách hai nhánh:
>
> $$X(Z) = \sum_{n=0}^{\infty} a^n Z^{-n} - \sum_{n=-\infty}^{-1} b^n Z^{-n}$$
>
> - Nhánh phải: $a^n u(n) \leftrightarrow \dfrac{1}{1 - a Z^{-1}}$ với $|Z| > |a|$.
> - Nhánh trái: $-b^n u(-n-1) \leftrightarrow \dfrac{1}{1 - b Z^{-1}}$ với $|Z| < |b|$.
>
> Khi miền giao khác rỗng, cộng hai phân thức:
>
> $$X(Z) = \frac{1}{1 - a Z^{-1}} + \frac{1}{1 - b Z^{-1}} = \frac{2 - (a + b)Z^{-1}}{(1 - a Z^{-1})(1 - b Z^{-1})} = \frac{Z\left[2Z - (a + b)\right]}{(Z - a)(Z - b)}$$
>
> - **Các điểm cực:** $Z_{p1} = a$, $Z_{p2} = b$.
> - **Các điểm không:** $Z_{01} = 0$, $Z_{02} = \dfrac{a + b}{2}$.

> **Question #2: Biện luận miền hội tụ theo $|a| = |b|$ và $|a| \ne |b|$**
>
> Biện luận sự tồn tại của $X(Z)$ và vẽ minh họa miền hội tụ $RC[X(Z)]$ trong các trường hợp $|a| < |b|$, $|a| = |b|$ và $|a| > |b|$.

> **Answer #2: Biện luận miền hội tụ theo $|a| = |b|$ và $|a| \ne |b|$**
>
> Giao hai miền hội tụ là $\{|Z| > |a|\} \cap \{|Z| < |b|\}$:
>
> - **Trường hợp $|a| < |b|$:** miền hội tụ là **hình vành khăn** $|a| < |Z| < |b|$, biến đổi $Z$ tồn tại.
> - **Trường hợp $|a| = |b|$:** $\{|Z| > |a|\} \cap \{|Z| < |a|\} = \emptyset \implies$ biến đổi $Z$ **không tồn tại**.
> - **Trường hợp $|a| > |b|$:** $\{|Z| > |a|\} \cap \{|Z| < |b|\} = \emptyset \implies$ biến đổi $Z$ **không tồn tại**.
>
> Minh họa miền hội tụ hình vành khăn khi $|a| < |b|$:
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 260 220" width="260" height="220">
>   <g stroke="currentColor" fill="none">
>     <circle cx="130" cy="110" r="54" stroke-opacity="0.18" stroke-width="32"/>
>     <circle cx="130" cy="110" r="38" stroke-width="1.3" stroke-dasharray="4,3"/>
>     <circle cx="130" cy="110" r="70" stroke-width="1.3" stroke-dasharray="4,3"/>
>     <line x1="25" y1="110" x2="238" y2="110" stroke-width="1.4"/>
>     <polygon points="238,110 230,106 230,114" fill="currentColor" stroke="none"/>
>     <line x1="130" y1="205" x2="130" y2="15" stroke-width="1.4"/>
>     <polygon points="130,15 126,23 134,23" fill="currentColor" stroke="none"/>
>     <line x1="130" y1="110" x2="157" y2="83" stroke-width="1"/>
>     <line x1="130" y1="110" x2="180" y2="159" stroke-width="1"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="11">
>     <text x="220" y="128">Re[Z]</text>
>     <text x="138" y="25">Im[Z]</text>
>     <text x="148" y="102">|a|</text>
>     <text x="162" y="140">|b|</text>
>     <text x="130" y="216" text-anchor="middle">ROC: |a| &lt; |Z| &lt; |b|</text>
>   </g>
> </svg>


### Dạng 2: Biến đổi Z ngược và tính chất biến đổi Z

#### Đề bài

**Bài tập 2.11.** Cho $X(Z) = \dfrac{Z^3}{Z - 1}$. *(Lưu ý lỗi in trong sách: mẫu số bị in nhầm thành $Z^{-1}$ thay vì $Z - 1$.)* Hãy tìm $x(n)$ dùng phương pháp khai triển thành phân thức tối giản.

> **Question #1: Biến đổi $Z$ ngược của $X(Z) = \frac{Z^3}{Z - 1}$**
>
> Khai triển $\frac{X(Z)}{Z}$ thành phân thức tối giản và tìm $x(n)$ ứng với cả hai miền hội tụ $|Z| > 1$ và $|Z| < 1$.

> **Answer #1: Biến đổi $Z$ ngược của $X(Z) = \frac{Z^3}{Z - 1}$**
>
> Lập tỷ số $\dfrac{X(Z)}{Z}$ và chia đa thức:
>
> $$\frac{X(Z)}{Z} = \frac{Z^2}{Z - 1} = \frac{(Z^2 - 1) + 1}{Z - 1} = Z + 1 + \frac{1}{Z - 1}$$
>
> Nhân cả hai vế với $Z$:
>
> $$X(Z) = Z^2 + Z + \frac{Z}{Z - 1}$$
>
> Lấy biến đổi $Z$ ngược theo từng miền hội tụ:
>
> - **Với $|Z| > 1$ (nhánh phải):**
>
> $$x(n) = \delta(n + 2) + \delta(n + 1) + u(n) = u(n + 2)$$
>
> - **Với $|Z| < 1$ (nhánh trái):**
>
> $$x(n) = \delta(n + 2) + \delta(n + 1) - u(-n - 1) = -u(-n - 3)$$

#### Đề bài

**Bài tập 2.12.** Hãy tìm biến đổi $Z$ ngược ứng với dãy nhân quả của:

$$X(Z) = \frac{4}{Z^3(2Z - 1)}, \qquad |Z| > \frac{1}{2}$$

> **Question #1: Biến đổi $Z$ ngược nhân quả của $X(Z) = \frac{4}{Z^3(2Z - 1)}$**
>
> Tìm $x(n)$ với miền hội tụ $|Z| > \frac{1}{2}$.

> **Answer #1: Biến đổi $Z$ ngược nhân quả của $X(Z) = \frac{4}{Z^3(2Z - 1)}$**
>
> **Cách 1 (tính chất dịch thời gian):** biến đổi $X(Z)$:
>
> $$X(Z) = \frac{2}{Z^3\left(Z - \frac{1}{2}\right)} = Z^{-4}\cdot\frac{2Z}{Z - \frac{1}{2}}$$
>
> Vì $\dfrac{2Z}{Z - 1/2} \leftrightarrow 2\left(\dfrac{1}{2}\right)^n u(n)$ ($|Z| > \frac{1}{2}$), nhân $Z^{-4}$ tương ứng dịch phải $4$ mẫu:
>
> $$x(n) = 2\left(\frac{1}{2}\right)^{n - 4} u(n - 4) = 32\left(\frac{1}{2}\right)^n u(n - 4)$$
>
> **Cách 2 (kiểm chứng bằng khai triển phân thức tối giản):**
>
> $$\frac{X(Z)}{Z} = \frac{2}{Z^4\left(Z - \frac{1}{2}\right)} = \frac{32}{Z - \frac{1}{2}} - \frac{32}{Z} - \frac{16}{Z^2} - \frac{8}{Z^3} - \frac{4}{Z^4}$$
>
> Nhân với $Z$ rồi lấy $IZT$ cho $|Z| > \frac{1}{2}$:
>
> $$x(n) = 32\left(\frac{1}{2}\right)^n u(n) - 32\delta(n) - 16\delta(n-1) - 8\delta(n-2) - 4\delta(n-3) = 32\left(\frac{1}{2}\right)^n u(n - 4)$$

#### Đề bài

**Bài tập 2.13.** Dùng phương pháp khai triển thành phân thức tối giản, hãy tìm biến đổi $Z$ ngược nhân quả với:

$$X(Z) = \frac{4Z^2 + 8Z}{4Z^2 - 5Z + 1}$$

> **Question #1: Biến đổi $Z$ ngược nhân quả của $X(Z) = \frac{4Z^2 + 8Z}{4Z^2 - 5Z + 1}$**
>
> Phân tích $X(Z)$ thành phân thức tối giản và tìm $x(n)$ nhân quả.

> **Answer #1: Biến đổi $Z$ ngược nhân quả của $X(Z) = \frac{4Z^2 + 8Z}{4Z^2 - 5Z + 1}$**
>
> Phân tích mẫu số: $4Z^2 - 5Z + 1 = (4Z - 1)(Z - 1) = 4\left(Z - \frac{1}{4}\right)(Z - 1)$. Lập tỷ số $\dfrac{X(Z)}{Z}$:
>
> $$\frac{X(Z)}{Z} = \frac{4Z + 8}{(4Z - 1)(Z - 1)} = \frac{Z + 2}{\left(Z - \frac{1}{4}\right)(Z - 1)} = \frac{A}{Z - \frac{1}{4}} + \frac{B}{Z - 1}$$
>
> Tìm các hệ số thặng dư:
>
> - $A = \left.\dfrac{Z + 2}{Z - 1}\right|_{Z = 1/4} = \dfrac{9/4}{-3/4} = -3$
> - $B = \left.\dfrac{Z + 2}{Z - 1/4}\right|_{Z = 1} = \dfrac{3}{3/4} = 4$
>
> Nhân cả hai vế với $Z$:
>
> $$X(Z) = \frac{-3Z}{Z - \frac{1}{4}} + \frac{4Z}{Z - 1}$$
>
> Với dãy nhân quả ($|Z| > 1$):
>
> $$x(n) = \left[4 - 3\left(\frac{1}{4}\right)^n\right] u(n)$$

#### Đề bài

**Bài tập 2.14.** Cho $X(Z) = \dfrac{Z}{(Z - 1)^2(Z - 2)}$. Dùng phương pháp khai triển thành phân thức tối giản, tìm $x(n)$ ứng với tất cả các miền hội tụ của $X(Z)$.

> **Question #1: Khai triển phân thức tối giản của $X(Z) = \frac{Z}{(Z - 1)^2(Z - 2)}$**
>
> Phân tích $\frac{X(Z)}{Z}$ thành tổng các phân thức tối giản (có cực kép tại $Z = 1$ và cực đơn tại $Z = 2$).

> **Answer #1: Khai triển phân thức tối giản của $X(Z) = \frac{Z}{(Z - 1)^2(Z - 2)}$**
>
> Lập tỷ số $\dfrac{X(Z)}{Z}$:
>
> $$\frac{X(Z)}{Z} = \frac{1}{(Z - 1)^2(Z - 2)} = \frac{A_1}{Z - 1} + \frac{A_2}{(Z - 1)^2} + \frac{B}{Z - 2}$$
>
> Tính các hệ số:
>
> - $B = \left.\dfrac{1}{(Z - 1)^2}\right|_{Z = 2} = 1$
> - $A_2 = \left.\dfrac{1}{Z - 2}\right|_{Z = 1} = -1$
> - $A_1 = \left.\dfrac{d}{dZ}\left(\dfrac{1}{Z - 2}\right)\right|_{Z = 1} = \left.\dfrac{-1}{(Z - 2)^2}\right|_{Z = 1} = -1$
>
> Nhân hai vế với $Z$:
>
> $$X(Z) = -\frac{Z}{Z - 1} - \frac{Z}{(Z - 1)^2} + \frac{Z}{Z - 2}$$

> **Question #2: Tìm $x(n)$ ứng với cả 3 miền hội tụ**
>
> Nêu biểu thức $x(n)$ trên từng miền hội tụ có thể có của $X(Z)$ ($|Z| > 2$, $1 < |Z| < 2$ và $|Z| < 1$) và vẽ minh họa các vòng tròn biên.

> **Answer #2: Tìm $x(n)$ ứng với cả 3 miền hội tụ**
>
> Các điểm cực nằm tại $Z_{p1,2} = 1$ (cực kép) và $Z_{p3} = 2$ (cực đơn), chia mặt phẳng $Z$ thành **3 miền hội tụ**:
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 280 230" width="280" height="230">
>   <g stroke="currentColor" fill="none">
>     <circle cx="140" cy="115" r="40" stroke-width="1.3" stroke-dasharray="4,3"/>
>     <circle cx="140" cy="115" r="80" stroke-width="1.3" stroke-dasharray="4,3"/>
>     <line x1="25" y1="115" x2="258" y2="115" stroke-width="1.4"/>
>     <polygon points="258,115 250,111 250,119" fill="currentColor" stroke="none"/>
>     <line x1="140" y1="215" x2="140" y2="15" stroke-width="1.4"/>
>     <polygon points="140,15 136,23 144,23" fill="currentColor" stroke="none"/>
>     <line x1="176" y1="111" x2="184" y2="119" stroke-width="2"/>
>     <line x1="184" y1="111" x2="176" y2="119" stroke-width="2"/>
>     <line x1="216" y1="111" x2="224" y2="119" stroke-width="2"/>
>     <line x1="224" y1="111" x2="216" y2="119" stroke-width="2"/>
>     <circle cx="140" cy="115" r="4" stroke-width="1.6"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="11">
>     <text x="236" y="133">Re[Z]</text>
>     <text x="148" y="25">Im[Z]</text>
>     <text x="171" y="133">1 (x2)</text>
>     <text x="218" y="133">2</text>
>     <text x="140" y="96" text-anchor="middle">III: |Z| &lt; 1</text>
>     <text x="140" y="59" text-anchor="middle">II: 1 &lt; |Z| &lt; 2</text>
>     <text x="140" y="28" text-anchor="middle" dx="-68">I: |Z| &gt; 2</text>
>   </g>
> </svg>
>
> Nhớ hai cặp cơ bản cho cực kép tại $1$:
>
> - $|Z| > 1$: $\dfrac{Z}{(Z - 1)^2} \leftrightarrow n\,u(n)$
> - $|Z| < 1$: $\dfrac{Z}{(Z - 1)^2} \leftrightarrow -n\,u(-n - 1)$
>
> Kết quả trên 3 miền:
>
> - **Miền I ($|Z| > 2$, nhân quả):**
>
> $$x(n) = -u(n) - n\,u(n) + 2^n u(n) = \left(2^n - n - 1\right) u(n)$$
>
> - **Miền II ($1 < |Z| < 2$, hai phía):**
>
> $$x(n) = -(n + 1)\,u(n) - 2^n u(-n - 1)$$
>
> - **Miền III ($|Z| < 1$, phản nhân quả):**
>
> $$x(n) = u(-n - 1) + n\,u(-n - 1) - 2^n u(-n - 1) = \left(n + 1 - 2^n\right) u(-n - 1)$$

#### Đề bài

**Bài tập 2.15.** Cho $X(Z) = \dfrac{1}{1 - \sqrt{3}Z^{-1} + Z^{-2}}$. Hãy tìm biến đổi $Z$ ngược bằng phương pháp khai triển thành chuỗi lũy thừa.

> **Question #1: Khai triển chuỗi lũy thừa cho $X(Z) = \frac{1}{1 - \sqrt{3}Z^{-1} + Z^{-2}}$**
>
> Tìm các số hạng đầu tiên và công thức đóng của $x(n)$ theo cả hai miền hội tụ $|Z| > 1$ (nhân quả) và $|Z| < 1$ (phản nhân quả).

> **Answer #1: Khai triển chuỗi lũy thừa cho $X(Z) = \frac{1}{1 - \sqrt{3}Z^{-1} + Z^{-2}}$**
>
> **1. Miền hội tụ $|Z| > 1$ (chia theo lũy thừa giảm của $Z$, tức tăng của $Z^{-1}$):**
>
> Thực hiện phép chia $1$ cho $1 - \sqrt{3}Z^{-1} + Z^{-2}$ (hoặc dùng truy hồi $x(n) = \sqrt{3}x(n-1) - x(n-2) + \delta(n)$):
>
> - $x(0) = 1$
> - $x(1) = \sqrt{3}$
> - $x(2) = \sqrt{3}(\sqrt{3}) - 1 = 2$
> - $x(3) = 2\sqrt{3} - \sqrt{3} = \sqrt{3}$
> - $x(4) = 3 - 2 = 1$
> - $x(5) = \sqrt{3} - \sqrt{3} = 0$
> - $x(6) = -1$
>
> Do đó:
>
> $$X(Z) = 1 + \sqrt{3}Z^{-1} + 2Z^{-2} + \sqrt{3}Z^{-3} + Z^{-4} + 0\cdot Z^{-5} - Z^{-6} - \dots$$
>
> Nhận xét $1 - \sqrt{3}Z^{-1} + Z^{-2} = 1 - 2\cos\left(\frac{\pi}{6}\right)Z^{-1} + Z^{-2}$, nên dạng đóng (đối chiếu BT 2.8 với $\gamma = 1, b = \frac{\pi}{6}$) là:
>
> $$x(n) = 2\sin\left[\frac{(n + 1)\pi}{6}\right] u(n) \qquad (\text{tuần hoàn chu kỳ } 12 \text{ với } n \ge 0)$$
>
> **2. Miền hội tụ $|Z| < 1$ (chia theo lũy thừa tăng của $Z$):**
>
> Viết lại $X(Z) = \dfrac{Z^2}{1 - \sqrt{3}Z + Z^2}$:
>
> $$X(Z) = Z^2 + \sqrt{3}Z^3 + 2Z^4 + \sqrt{3}Z^5 + Z^6 + \dots$$
>
> Dạng đóng:
>
> $$x(n) = -2\sin\left[\frac{(n + 1)\pi}{6}\right] u(-n - 1)$$

#### Đề bài

**Bài tập 2.16.** Cho $X(Z) = \dfrac{Z^{-1}}{1 - \sqrt{2}Z^{-1} + Z^{-2}}$. Hãy tìm biến đổi $Z$ ngược bằng phương pháp khai triển thành chuỗi lũy thừa.

> **Question #1: Khai triển chuỗi lũy thừa cho $X(Z) = \frac{Z^{-1}}{1 - \sqrt{2}Z^{-1} + Z^{-2}}$**
>
> Tìm các số hạng đầu tiên và công thức đóng của $x(n)$ theo cả hai miền hội tụ $|Z| > 1$ và $|Z| < 1$.

> **Answer #1: Khai triển chuỗi lũy thừa cho $X(Z) = \frac{Z^{-1}}{1 - \sqrt{2}Z^{-1} + Z^{-2}}$**
>
> **1. Miền hội tụ $|Z| > 1$ (nhân quả):**
>
> Thực hiện phép chia $Z^{-1}$ cho $1 - \sqrt{2}Z^{-1} + Z^{-2}$ (truy hồi $x(n) = \sqrt{2}x(n-1) - x(n-2) + \delta(n-1)$):
>
> - $x(0) = 0$
> - $x(1) = 1$
> - $x(2) = \sqrt{2}$
> - $x(3) = 2 - 1 = 1$
> - $x(4) = \sqrt{2} - \sqrt{2} = 0$
> - $x(5) = -1$
> - $x(6) = -\sqrt{2}$
> - $x(7) = -1$
>
> Do đó:
>
> $$X(Z) = Z^{-1} + \sqrt{2}Z^{-2} + Z^{-3} + 0\cdot Z^{-4} - Z^{-5} - \sqrt{2}Z^{-6} - Z^{-7} + \dots$$
>
> Vì $1 - \sqrt{2}Z^{-1} + Z^{-2} = 1 - 2\cos\left(\frac{\pi}{4}\right)Z^{-1} + Z^{-2}$, dạng đóng là:
>
> $$x(n) = \sqrt{2}\sin\left(\frac{n\pi}{4}\right) u(n) \qquad (\text{tuần hoàn chu kỳ } 8 \text{ với } n \ge 0)$$
>
> **2. Miền hội tụ $|Z| < 1$ (phản nhân quả):**
>
> Viết lại $X(Z) = \dfrac{Z}{1 - \sqrt{2}Z + Z^2} = Z + \sqrt{2}Z^2 + Z^3 + 0\cdot Z^4 - Z^5 - \dots$:
>
> $$x(n) = -\sqrt{2}\sin\left(\frac{n\pi}{4}\right) u(-n - 1)$$

#### Đề bài

**Bài tập 2.17.** Hãy tìm biến đổi $Z$ ngược của:

$$X(Z) = e^Z + e^{1/Z}$$

> **Question #1: Biến đổi $Z$ ngược của $X(Z) = e^Z + e^{1/Z}$**
>
> Khai triển chuỗi Laurent của $X(Z) = e^Z + e^{1/Z}$ trên miền hội tụ $0 < |Z| < \infty$ để suy ra $x(n)$.

> **Answer #1: Biến đổi $Z$ ngược của $X(Z) = e^Z + e^{1/Z}$**
>
> Áp dụng khai triển Maclaurin $e^w = \sum_{k=0}^{\infty} \dfrac{w^k}{k!}$ cho từng số hạng:
>
> $$X(Z) = \sum_{k=0}^{\infty} \frac{Z^k}{k!} + \sum_{n=0}^{\infty} \frac{Z^{-n}}{n!}$$
>
> Đổi chỉ số $n = -k$ ở tổng thứ nhất:
>
> $$X(Z) = \sum_{n=-\infty}^{0} \frac{Z^{-n}}{(-n)!} + \sum_{n=0}^{\infty} \frac{Z^{-n}}{n!} = 2 + \sum_{n \ne 0} \frac{1}{|n|!}\,Z^{-n}$$
>
> *(Chú ý tại $n = 0$ cả hai tổng đều đóng góp $\frac{1}{0!} = 1$, nên $x(0) = 1 + 1 = 2$.)*
>
> **Kết luận:**
>
> $$x(n) = \begin{cases} 2 & n = 0 \\ \dfrac{1}{|n|!} & n \ne 0 \end{cases} = \frac{1}{|n|!} + \delta(n)$$

#### Đề bài

**Bài tập 2.18.** Cho các quan hệ $ZT[x_1(n)] = X_1(Z)$, $ZT[x_2(n)] = X_2(Z)$ và $X_2(Z) = X_1(Z^M)$ ($M$ nguyên dương).

- a) Hãy tìm $x_2(n)$ theo hàm của $x_1(n)$.
- b) Hãy tìm $x_2(n)$ nếu $X_2(Z) = \dfrac{Z^M}{Z^M - 1}$.

> **Question #1: Câu a (Tìm $x_2(n)$ khi $X_2(Z) = X_1(Z^M)$)**
>
> Biểu diễn dãy $x_2(n)$ theo $x_1(n)$ (tính chất nội suy / chèn $0$ theo hệ số $M$).

> **Answer #1: Câu a (Tìm $x_2(n)$ khi $X_2(Z) = X_1(Z^M)$)**
>
> Theo định nghĩa biến đổi $Z$:
>
> $$X_1(Z) = \sum_{k=-\infty}^{\infty} x_1(k)\,Z^{-k}$$
>
> Thay $Z$ bằng $Z^M$:
>
> $$X_2(Z) = X_1(Z^M) = \sum_{k=-\infty}^{\infty} x_1(k)\,Z^{-kM}$$
>
> Đồng nhất hệ số của $Z^{-n}$ trong $X_2(Z) = \sum_{n=-\infty}^{\infty} x_2(n)\,Z^{-n}$, ta thấy hệ số chỉ khác $0$ khi $n = kM$ (tức $n$ chia hết cho $M$):
>
> $$x_2(n) = \begin{cases} x_1\left(\dfrac{n}{M}\right) & n = kM,\; k \in \mathbb{Z} \\ 0 & n \text{ còn lại} \end{cases}$$
>
> Nghĩa là $x_2(n)$ thu được bằng cách chèn $M - 1$ mẫu $0$ giữa hai mẫu liên tiếp của $x_1(n)$.

> **Question #2: Câu b (Tìm $x_2(n)$ khi $X_2(Z) = \frac{Z^M}{Z^M - 1}$)**
>
> Áp dụng kết quả câu a để tìm $x_2(n)$ cho $X_2(Z) = \frac{Z^M}{Z^M - 1}$ (xét cả hai miền hội tụ $|Z| > 1$ và $|Z| < 1$).

> **Answer #2: Câu b (Tìm $x_2(n)$ khi $X_2(Z) = \frac{Z^M}{Z^M - 1}$)**
>
> Nhận xét $X_2(Z) = \dfrac{Z^M}{Z^M - 1} = X_1(Z^M)$ với $X_1(Z) = \dfrac{Z}{Z - 1}$.
>
> - **Với $|Z| > 1$ (nhân quả):** $x_1(k) = u(k)$. Áp dụng câu a:
>
> $$x_2(n) = \begin{cases} 1 & n = kM,\; k = 0, 1, 2, \dots \\ 0 & n \text{ còn lại} \end{cases} = \sum_{k=0}^{\infty} \delta(n - kM)$$
>
> - **Với $|Z| < 1$ (phản nhân quả):** $x_1(k) = -u(-k - 1)$. Áp dụng câu a:
>
> $$x_2(n) = -\sum_{k=1}^{\infty} \delta(n + kM)$$

#### Đề bài

**Bài tập 2.19.** Nếu tín hiệu $x(n)$ thỏa $x(n) = 0$ với $n < 0$ và tuần hoàn với chu kỳ $N$ trên miền $n \ge 0$ ($x(n) = x(n + N)$ với $n \ge 0$), thì ta có:

$$X(Z) = F(Z)\sum_{n=0}^{N-1} x(n)\,Z^{-n}$$

Hãy tìm $F(Z)$ và miền hội tụ.

> **Question #1: Tìm hàm $F(Z)$ cho dãy nhân quả tuần hoàn chu kỳ $N$**
>
> Chứng minh và tìm biểu thức $F(Z)$ cùng miền hội tụ của nó.

> **Answer #1: Tìm hàm $F(Z)$ cho dãy nhân quả tuần hoàn chu kỳ $N$**
>
> Tách tổng biến đổi $Z$ thành từng chu kỳ dài $N$:
>
> $$X(Z) = \sum_{k=0}^{\infty} \sum_{m=0}^{N-1} x(kN + m)\,Z^{-(kN + m)}$$
>
> Do $x(kN + m) = x(m)$ với mọi $k \ge 0$:
>
> $$X(Z) = \left(\sum_{k=0}^{\infty} Z^{-kN}\right)\left(\sum_{m=0}^{N-1} x(m)\,Z^{-m}\right)$$
>
> Cấp số nhân $\sum_{k=0}^{\infty} (Z^{-N})^k$ hội tụ khi $|Z^{-N}| < 1 \iff |Z| > 1$ và có tổng bằng $\dfrac{1}{1 - Z^{-N}}$.
>
> **Kết luận:**
>
> $$F(Z) = \frac{1}{1 - Z^{-N}} = \frac{Z^N}{Z^N - 1}, \qquad RC: |Z| > 1$$

#### Đề bài

**Bài tập 2.20.** Hàm truyền đạt của một hệ thống số được cho bởi biểu thức sau (với $N$ lẻ):

$$H(Z) = \frac{G(Z^2) + Z^{-\frac{N-1}{2}}}{2}$$

Hãy tìm đáp ứng xung $h(n)$ theo hàm của $g(n)$.

> **Question #1: Tìm $h(n)$ theo $g(n)$ từ $H(Z) = \frac{1}{2}[G(Z^2) + Z^{-(N-1)/2}]$**
>
> Biểu diễn đáp ứng xung $h(n)$ theo $g(n)$ (áp dụng tính chất co giãn $G(Z^2)$ và tính chất dịch thời gian).

> **Answer #1: Tìm $h(n)$ theo $g(n)$ từ $H(Z) = \frac{1}{2}[G(Z^2) + Z^{-(N-1)/2}]$**
>
> Theo kết quả BT 2.18a (với $M = 2$), biến đổi $Z$ ngược của $G(Z^2)$ là:
>
> $$g_2(n) = \begin{cases} g\left(\dfrac{n}{2}\right) & n \text{ chẵn} \\ 0 & n \text{ lẻ} \end{cases}$$
>
> Biến đổi $Z$ ngược của $Z^{-\frac{N-1}{2}}$ là $\delta\left(n - \dfrac{N-1}{2}\right)$.
>
> Áp dụng tính tuyến tính:
>
> $$h(n) = \frac{1}{2}\,g_2(n) + \frac{1}{2}\,\delta\left(n - \frac{N-1}{2}\right) = \begin{cases} \dfrac{1}{2}g\left(\dfrac{n}{2}\right) + \dfrac{1}{2}\delta\left(n - \dfrac{N-1}{2}\right) & n \text{ chẵn} \\ \dfrac{1}{2}\delta\left(n - \dfrac{N-1}{2}\right) & n \text{ lẻ} \end{cases}$$


### Dạng 3: Hàm truyền đạt và giải phương trình sai phân trong miền Z

#### Đề bài

**Bài tập 2.21.** Cho một hệ thống tuyến tính bất biến và nhân quả có đáp ứng xung $h(n) = b^n u(n)$ và kích thích nhân quả $x(n) = a^n u(n)$ ($a \ne b$). Hãy ứng dụng biến đổi $Z$ để tìm đáp ứng ra $y(n)$.

> **Question #1: Tìm đáp ứng ra $y(n)$ trong miền $Z$ khi $h(n) = b^n u(n)$, $x(n) = a^n u(n)$**
>
> Tìm $H(Z)$, $X(Z)$, $Y(Z)$ và đáp ứng ra $y(n)$ với $a \ne b$.

> **Answer #1: Tìm đáp ứng ra $y(n)$ trong miền $Z$ khi $h(n) = b^n u(n)$, $x(n) = a^n u(n)$**
>
> Chuyển sang miền $Z$:
>
> $$H(Z) = \frac{Z}{Z - b} \quad (|Z| > |b|), \qquad X(Z) = \frac{Z}{Z - a} \quad (|Z| > |a|)$$
>
> Đáp ứng ra trong miền $Z$ (hội tụ khi $|Z| > \max(|a|, |b|)$):
>
> $$Y(Z) = H(Z)\,X(Z) = \frac{Z^2}{(Z - a)(Z - b)}$$
>
> Khai triển $\dfrac{Y(Z)}{Z}$ thành phân thức tối giản:
>
> $$\frac{Y(Z)}{Z} = \frac{Z}{(Z - a)(Z - b)} = \frac{a}{a - b}\cdot\frac{1}{Z - a} - \frac{b}{a - b}\cdot\frac{1}{Z - b}$$
>
> Nhân hai vế với $Z$ và lấy $IZT$ nhân quả:
>
> $$y(n) = \frac{a^{n+1} - b^{n+1}}{a - b}\,u(n)$$

#### Đề bài

**Bài tập 2.22.** Một hệ thống tuyến tính bất biến có phương trình sai phân:

$$y(n) = 3\,y(n-1) - 2\,y(n-2) + x(n)$$

với điều kiện đầu $y(-1) = y(-2) = 0$.

> **Question #1: Câu a (Tìm hàm truyền đạt $H(Z)$)**
>
> Tìm hàm truyền đạt $H(Z)$ và xác định các điểm cực, điểm không của hệ thống.

> **Answer #1: Câu a (Tìm hàm truyền đạt $H(Z)$)**
>
> Lấy biến đổi $Z$ hai vế (điều kiện đầu bằng $0$):
>
> $$Y(Z)\left(1 - 3Z^{-1} + 2Z^{-2}\right) = X(Z)$$
>
> Suy ra:
>
> $$H(Z) = \frac{Y(Z)}{X(Z)} = \frac{1}{1 - 3Z^{-1} + 2Z^{-2}} = \frac{Z^2}{Z^2 - 3Z + 2} = \frac{Z^2}{(Z - 1)(Z - 2)}$$
>
> - Điểm không: không kép $Z_{01,2} = 0$.
> - Điểm cực: $Z_{p1} = 1$, $Z_{p2} = 2$.

> **Question #2: Câu b (Nghiên cứu tính ổn định và nhân quả)**
>
> Hệ thống có nhân quả và ổn định không? Giải thích dựa trên vị trí cực và miền hội tụ.

> **Answer #2: Câu b (Nghiên cứu tính ổn định và nhân quả)**
>
> - **Tính nhân quả:** hệ có điều kiện đầu bằng $0$ (đáp ứng xung bắt đầu từ $n = 0$), tương ứng miền hội tụ ngoài cùng $|Z| > 2$ $\implies$ hệ **nhân quả**.
> - **Tính ổn định:** hệ chỉ ổn định khi miền hội tụ chứa vòng tròn đơn vị $|Z| = 1$. Do hệ nhân quả có $RC: |Z| > 2$ không chứa vòng tròn đơn vị (hơn nữa cực $Z_{p1} = 1$ nằm ngay trên vòng tròn đơn vị nên **không tồn tại bất kỳ ROC nào chứa $|Z| = 1$**) $\implies$ hệ **không ổn định**.

> **Question #3: Câu c (Tìm đáp ứng xung $h(n)$)**
>
> Tìm đáp ứng xung $h(n)$ của hệ thống nhân quả trên.

> **Answer #3: Câu c (Tìm đáp ứng xung $h(n)$)**
>
> Khai triển $\dfrac{H(Z)}{Z}$ thành phân thức tối giản:
>
> $$\frac{H(Z)}{Z} = \frac{Z}{(Z - 1)(Z - 2)} = \frac{-1}{Z - 1} + \frac{2}{Z - 2}$$
>
> Nhân hai vế với $Z$ và lấy $IZT$ nhân quả ($|Z| > 2$):
>
> $$h(n) = \left(2\cdot 2^n - 1\right) u(n) = \left(2^{n+1} - 1\right) u(n)$$

#### Đề bài

**Bài tập 2.23.** Cho hệ thống tuyến tính bất biến mô tả bởi phương trình sai phân:

$$y(n) = 0{,}3\,y(n-1) + 0{,}3\,y(n-2) - 0{,}3\,x(n)$$

với điều kiện đầu $y(-1) = y(-2) = 0$.

> **Question #1: Câu a (Tìm hàm truyền đạt $H(Z)$)**
>
> Tìm hàm truyền đạt $H(Z)$ của hệ thống.

> **Answer #1: Câu a (Tìm hàm truyền đạt $H(Z)$)**
>
> Chuyển sang miền $Z$:
>
> $$Y(Z)\left(1 - 0{,}3Z^{-1} - 0{,}3Z^{-2}\right) = -0{,}3\,X(Z)$$
>
> Suy ra:
>
> $$H(Z) = \frac{-0{,}3}{1 - 0{,}3Z^{-1} - 0{,}3Z^{-2}} = \frac{-0{,}3Z^2}{Z^2 - 0{,}3Z - 0{,}3}$$

> **Question #2: Câu b (Tìm đáp ứng xung $h(n)$)**
>
> Tìm các điểm cực và đáp ứng xung nhân quả $h(n)$ của hệ thống.

> **Answer #2: Câu b (Tìm đáp ứng xung $h(n)$)**
>
> Giải phương trình mẫu số $Z^2 - 0{,}3Z - 0{,}3 = 0$:
>
> $$Z_{p1,2} = \frac{0{,}3 \pm \sqrt{0{,}09 + 1{,}2}}{2} = \frac{3 \pm \sqrt{129}}{20}$$
>
> Xấp xỉ: $Z_{p1} \approx 0{,}7179$, $Z_{p2} \approx -0{,}4179$, và $Z_{p1} - Z_{p2} = \dfrac{\sqrt{129}}{10}$.
>
> Khai triển $\dfrac{H(Z)}{Z} = \dfrac{-0{,}3Z}{(Z - Z_{p1})(Z - Z_{p2})} = \dfrac{-0{,}3}{Z_{p1} - Z_{p2}}\left(\dfrac{Z_{p1}}{Z - Z_{p1}} - \dfrac{Z_{p2}}{Z - Z_{p2}}\right)$:
>
> $$h(n) = -\frac{0{,}3}{\sqrt{129}/10}\left(Z_{p1}^{n+1} - Z_{p2}^{n+1}\right) u(n) = -\frac{3}{\sqrt{129}}\left[\left(\frac{3 + \sqrt{129}}{20}\right)^{n+1} - \left(\frac{3 - \sqrt{129}}{20}\right)^{n+1}\right] u(n)$$

> **Question #3: Câu c (Nghiên cứu tính ổn định và nhân quả)**
>
> Hệ thống nhân quả này có ổn định không? Giải thích.

> **Answer #3: Câu c (Nghiên cứu tính ổn định và nhân quả)**
>
> - **Tính nhân quả:** điều kiện đầu bằng $0$ ứng với miền hội tụ $|Z| > |Z_{p1}| \approx 0{,}7179 \implies$ hệ **nhân quả**.
> - **Tính ổn định:** cả hai điểm cực đều thỏa $|Z_{p1}| \approx 0{,}7179 < 1$ và $|Z_{p2}| \approx 0{,}4179 < 1$ (đều nằm bên trong vòng tròn đơn vị, nên $RC$ chứa vòng tròn đơn vị $|Z| = 1$) $\implies$ hệ **ổn định**.

#### Đề bài

**Bài tập 2.24.** Hãy dùng biến đổi $Z$ một phía để giải các phương trình sai phân sau đây (áp dụng tính chất trễ một phía $ZT^1[y(n-k)] = Z^{-k}Y^1(Z) + \sum_{m=1}^{k} y(-m)\,Z^{m-k}$).

> **Question #1: Câu a ($y(n) = -\frac{1}{2}y(n-1) + \frac{1}{4}y(n-2)$, $y(-1) = y(-2) = 1$)**
>
> Giải phương trình $y(n) = -\frac{1}{2}y(n-1) + \frac{1}{4}y(n-2)$ với $y(-1) = y(-2) = 1$ bằng biến đổi $Z$ một phía.

> **Answer #1: Câu a ($y(n) = -\frac{1}{2}y(n-1) + \frac{1}{4}y(n-2)$, $y(-1) = y(-2) = 1$)**
>
> Lấy biến đổi $Z$ một phía hai vế:
>
> $$Y^1(Z) = -\frac{1}{2}\left[Z^{-1}Y^1(Z) + y(-1)\right] + \frac{1}{4}\left[Z^{-2}Y^1(Z) + y(-2) + Z^{-1}y(-1)\right]$$
>
> Thay $y(-1) = y(-2) = 1$ và gom $Y^1(Z)$:
>
> $$Y^1(Z)\left(1 + \frac{1}{2}Z^{-1} - \frac{1}{4}Z^{-2}\right) = -\frac{1}{2} + \frac{1}{4} + \frac{1}{4}Z^{-1} = -\frac{1}{4} + \frac{1}{4}Z^{-1}$$
>
> Suy ra:
>
> $$Y^1(Z) = \frac{-\frac{1}{4}Z^2 + \frac{1}{4}Z}{Z^2 + \frac{1}{2}Z - \frac{1}{4}} = \frac{-\frac{1}{4}Z(Z - 1)}{(Z - Z_1)(Z - Z_2)}$$
>
> với hai cực $Z_{1,2} = \dfrac{-1 \pm \sqrt{5}}{4}$ ($Z_1 - Z_2 = \dfrac{\sqrt{5}}{2}$).
>
> Khai triển $\dfrac{Y^1(Z)}{Z} = \dfrac{A}{Z - Z_1} + \dfrac{B}{Z - Z_2}$:
>
> - $A = \dfrac{-\frac{1}{4}Z_1 + \frac{1}{4}}{Z_1 - Z_2} = \dfrac{(5 - \sqrt{5})/16}{\sqrt{5}/2} = \dfrac{\sqrt{5} - 1}{8}$
> - $B = \dfrac{-\frac{1}{4}Z_2 + \frac{1}{4}}{Z_2 - Z_1} = -\dfrac{\sqrt{5} + 1}{8}$
>
> Lấy $IZT$ nhân quả (kiểm tra: $y(0) = -\frac{1}{4}$, $y(1) = \frac{3}{8}$, $y(2) = -\frac{1}{4}$):
>
> $$y(n) = \left[\frac{\sqrt{5} - 1}{8}\left(\frac{-1 + \sqrt{5}}{4}\right)^n - \frac{\sqrt{5} + 1}{8}\left(\frac{-1 - \sqrt{5}}{4}\right)^n\right] u(n)$$

> **Question #2: Câu b ($y(n) = \frac{1}{2}y(n-1) + (1/3)^n u(n)$, $y(-1) = 1$)**
>
> Giải phương trình $y(n) = \frac{1}{2}y(n-1) + x(n)$ với $x(n) = \left(\frac{1}{3}\right)^n u(n)$ và $y(-1) = 1$ bằng biến đổi $Z$ một phía.

> **Answer #2: Câu b ($y(n) = \frac{1}{2}y(n-1) + (1/3)^n u(n)$, $y(-1) = 1$)**
>
> Lấy biến đổi $Z$ một phía hai vế:
>
> $$Y^1(Z) = \frac{1}{2}\left[Z^{-1}Y^1(Z) + y(-1)\right] + \frac{1}{1 - \frac{1}{3}Z^{-1}}$$
>
> Thay $y(-1) = 1$:
>
> $$Y^1(Z)\left(1 - \frac{1}{2}Z^{-1}\right) = \frac{1}{2} + \frac{1}{1 - \frac{1}{3}Z^{-1}}$$
>
> $$Y^1(Z) = \frac{1/2}{1 - \frac{1}{2}Z^{-1}} + \frac{1}{\left(1 - \frac{1}{2}Z^{-1}\right)\left(1 - \frac{1}{3}Z^{-1}\right)}$$
>
> Tách phân thức số hạng thứ hai: $\dfrac{1}{\left(1 - \frac{1}{2}Z^{-1}\right)\left(1 - \frac{1}{3}Z^{-1}\right)} = \dfrac{3}{1 - \frac{1}{2}Z^{-1}} - \dfrac{2}{1 - \frac{1}{3}Z^{-1}}$.
>
> Cộng lại:
>
> $$Y^1(Z) = \frac{7/2}{1 - \frac{1}{2}Z^{-1}} - \frac{2}{1 - \frac{1}{3}Z^{-1}}$$
>
> Lấy biến đổi $Z$ ngược nhân quả:
>
> $$y(n) = \left[\frac{7}{2}\left(\frac{1}{2}\right)^n - 2\left(\frac{1}{3}\right)^n\right] u(n)$$

> **Question #3: Câu c ($y(n) = \frac{1}{4}y(n-2) + u(n)$, $y(-1) = 0$, $y(-2) = 1$)**
>
> Giải phương trình $y(n) = \frac{1}{4}y(n-2) + u(n)$ với $y(-1) = 0$, $y(-2) = 1$ bằng biến đổi $Z$ một phía.

> **Answer #3: Câu c ($y(n) = \frac{1}{4}y(n-2) + u(n)$, $y(-1) = 0$, $y(-2) = 1$)**
>
> Lấy biến đổi $Z$ một phía hai vế:
>
> $$Y^1(Z) = \frac{1}{4}\left[Z^{-2}Y^1(Z) + y(-2) + Z^{-1}y(-1)\right] + \frac{1}{1 - Z^{-1}}$$
>
> Thay $y(-1) = 0$, $y(-2) = 1$:
>
> $$Y^1(Z)\left(1 - \frac{1}{4}Z^{-2}\right) = \frac{1}{4} + \frac{1}{1 - Z^{-1}}$$
>
> Tách thành hai thành phần:
>
> - Thành phần tự do (từ điều kiện đầu):
>
> $$\frac{1/4}{1 - \frac{1}{4}Z^{-2}} = \frac{1/8}{1 - \frac{1}{2}Z^{-1}} + \frac{1/8}{1 + \frac{1}{2}Z^{-1}}$$
>
> - Thành phần ép buộc (từ $u(n)$):
>
> $$\frac{Z^3}{(Z - 1)\left(Z - \frac{1}{2}\right)\left(Z + \frac{1}{2}\right)} = \frac{4/3}{1 - Z^{-1}} - \frac{1/2}{1 - \frac{1}{2}Z^{-1}} + \frac{1/6}{1 + \frac{1}{2}Z^{-1}}$$
>
> Cộng hai thành phần lại ($\frac{1}{8} - \frac{1}{2} = -\frac{3}{8}$ và $\frac{1}{8} + \frac{1}{6} = \frac{7}{24}$):
>
> $$Y^1(Z) = \frac{4/3}{1 - Z^{-1}} - \frac{3/8}{1 - \frac{1}{2}Z^{-1}} + \frac{7/24}{1 + \frac{1}{2}Z^{-1}}$$
>
> Lấy $IZT$ nhân quả (kiểm tra: $y(0) = \frac{5}{4}$, $y(1) = 1$):
>
> $$y(n) = \left[\frac{4}{3} - \frac{3}{8}\left(\frac{1}{2}\right)^n + \frac{7}{24}\left(-\frac{1}{2}\right)^n\right] u(n)$$

#### Đề bài

**Bài tập 2.25.** Cho hai hệ thống được mô tả bởi hai phương trình sai phân sau đây:

- a) $y(n) = y(n-1) + x(n) - 3\,x(n-1) + 2\,x(n-2)$
- b) $y(n) = x(n) - 2\,x(n-1)$

Hãy so sánh hai hệ thống này và rút ra nhận xét.

> **Question #1: So sánh hai hệ thống qua hàm truyền đạt $H(Z)$ và thực tế thực hiện**
>
> Tìm $H_a(Z)$ và $H_b(Z)$, so sánh hai hệ thống và nêu nhận xét quan trọng về triệt tiêu cực – không tại $Z = 1$.

> **Answer #1: So sánh hai hệ thống qua hàm truyền đạt $H(Z)$ và thực tế thực hiện**
>
> Tìm hàm truyền đạt của từng hệ (với điều kiện đầu bằng $0$):
>
> - **Hệ a (hệ đệ quy / IIR):**
>
> $$H_a(Z) = \frac{1 - 3Z^{-1} + 2Z^{-2}}{1 - Z^{-1}} = \frac{(1 - Z^{-1})(1 - 2Z^{-1})}{1 - Z^{-1}} = 1 - 2Z^{-1}$$
>
> - **Hệ b (hệ không đệ quy / FIR):**
>
> $$H_b(Z) = 1 - 2Z^{-1}$$
>
> **Nhận xét:**
>
> - Về lý thuyết (điều kiện đầu bằng $0$, triệt tiêu chính xác cực $Z_p = 1$ và không $Z_0 = 1$), hai hệ có cùng hàm truyền đạt $H(Z) = 1 - 2Z^{-1}$ và cùng đáp ứng xung $h(n) = \delta(n) - 2\delta(n-1)$.
> - Về thực tế thực hiện, **hệ b tốt hơn hẳn**: hệ b là hệ FIR ít phần tử trễ và bộ cộng hơn, không có phản hồi nên luôn ổn định với mọi điều kiện đầu và sai số hệ số. Ngược lại, hệ a có vòng phản hồi đặt cực đúng trên vòng tròn đơn vị $Z = 1$; nếu có điều kiện đầu khác $0$ hoặc sai số làm tròn/lượng tử hóa hệ số khiến cực và không không triệt tiêu hoàn toàn, hệ a sẽ mất ổn định (hoặc sinh thành phần trôi hằng số).


### Dạng 4: Xét độ ổn định qua vị trí cực và tiêu chuẩn Jury

#### Đề bài

**Bài tập 2.26.** Hãy dựa vào vị trí các điểm cực trên mặt phẳng $Z$ để xác định độ ổn định của các hệ thống nhân quả có hàm truyền đạt như sau:

- a) $H_1(Z) = 1 + Z^{-1} - 2Z^{-2} + Z^{-3}$
- b) $H_2(Z) = \dfrac{1 - Z^{-1}}{\left(1 + \frac{1}{2}Z^{-2}\right)(1 - 0{,}3Z^{-1})}$
- c) $H_3(Z) = \dfrac{1}{(Z + 0{,}5)(Z^2 - Z + 1)}$

> **Question #1: Xét ổn định câu a ($H_1(Z) = 1 + Z^{-1} - 2Z^{-2} + Z^{-3}$)**
>
> Dựa vào vị trí điểm cực trên mặt phẳng $Z$, hệ thống $H_1(Z)$ có ổn định không?

> **Answer #1: Xét ổn định câu a ($H_1(Z) = 1 + Z^{-1} - 2Z^{-2} + Z^{-3}$)**
>
> Viết lại $H_1(Z)$ theo lũy thừa dương của $Z$:
>
> $$H_1(Z) = \frac{Z^3 + Z^2 - 2Z + 1}{Z^3}$$
>
> Hệ chỉ có duy nhất một điểm cực bội $3$ tại gốc tọa độ $Z_{p1,2,3} = 0$, thỏa $|0| < 1$ (nằm hoàn toàn bên trong vòng tròn đơn vị).
>
> **Kết luận:** Hệ thống **ổn định** (hệ không đệ quy / FIR luôn ổn định).

> **Question #2: Xét ổn định câu b ($H_2(Z)$)**
>
> Xác định các điểm cực của $H_2(Z) = \frac{1 - Z^{-1}}{(1 + \frac{1}{2}Z^{-2})(1 - 0{,}3Z^{-1})}$, minh họa vị trí cực so với vòng tròn đơn vị và kết luận tính ổn định.

> **Answer #2: Xét ổn định câu b ($H_2(Z)$)**
>
> Nhân tử và mẫu với $Z^3$:
>
> $$H_2(Z) = \frac{Z^2(Z - 1)}{\left(Z^2 + \frac{1}{2}\right)(Z - 0{,}3)}$$
>
> Các điểm cực:
>
> - $Z_{p1} = 0{,}3 \implies |Z_{p1}| = 0{,}3 < 1$.
> - $Z_{p2,3} = \pm j\dfrac{\sqrt{2}}{2} \approx \pm j\,0{,}707 \implies |Z_{p2,3}| = \dfrac{\sqrt{2}}{2} \approx 0{,}707 < 1$.
>
> Tất cả các điểm cực đều nằm **bên trong** vòng tròn đơn vị $|Z| = 1$.
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 250 220" width="250" height="220">
>   <g stroke="currentColor" fill="none">
>     <circle cx="125" cy="110" r="70" stroke-width="1.4" stroke-dasharray="4,3"/>
>     <line x1="25" y1="110" x2="228" y2="110" stroke-width="1.4"/>
>     <polygon points="228,110 220,106 220,114" fill="currentColor" stroke="none"/>
>     <line x1="125" y1="205" x2="125" y2="15" stroke-width="1.4"/>
>     <polygon points="125,15 121,23 129,23" fill="currentColor" stroke="none"/>
>     <line x1="142" y1="106" x2="150" y2="114" stroke-width="2"/>
>     <line x1="150" y1="106" x2="142" y2="114" stroke-width="2"/>
>     <line x1="121" y1="56.5" x2="129" y2="64.5" stroke-width="2"/>
>     <line x1="129" y1="56.5" x2="121" y2="64.5" stroke-width="2"/>
>     <line x1="121" y1="155.5" x2="129" y2="163.5" stroke-width="2"/>
>     <line x1="129" y1="155.5" x2="121" y2="163.5" stroke-width="2"/>
>     <circle cx="125" cy="110" r="4" stroke-width="1.6"/>
>     <circle cx="195" cy="110" r="4" stroke-width="1.6"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="11">
>     <text x="210" y="128">Re[Z]</text>
>     <text x="133" y="25">Im[Z]</text>
>     <text x="134" y="126">0,3</text>
>     <text x="199" y="102">1</text>
>     <text x="134" y="64">j√2/2</text>
>     <text x="134" y="164">-j√2/2</text>
>   </g>
> </svg>
>
> **Kết luận:** Hệ thống **ổn định**.

> **Question #3: Xét ổn định câu c ($H_3(Z)$)**
>
> Xác định các điểm cực của $H_3(Z) = \frac{1}{(Z + 0{,}5)(Z^2 - Z + 1)}$, minh họa vị trí cực so với vòng tròn đơn vị và kết luận tính ổn định.

> **Answer #3: Xét ổn định câu c ($H_3(Z)$)**
>
> Tìm nghiệm của mẫu số $(Z + 0{,}5)(Z^2 - Z + 1) = 0$:
>
> - $Z_{p1} = -0{,}5 \implies |Z_{p1}| = 0{,}5 < 1$ (bên trong vòng tròn đơn vị).
> - $Z_{p2,3} = \dfrac{1 \pm j\sqrt{3}}{2} = e^{\pm j\pi/3} \implies |Z_{p2,3}| = \sqrt{\dfrac{1}{4} + \dfrac{3}{4}} = 1$ (nằm **ngay trên** vòng tròn đơn vị).
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 250 220" width="250" height="220">
>   <g stroke="currentColor" fill="none">
>     <circle cx="125" cy="110" r="70" stroke-width="1.4" stroke-dasharray="4,3"/>
>     <line x1="25" y1="110" x2="228" y2="110" stroke-width="1.4"/>
>     <polygon points="228,110 220,106 220,114" fill="currentColor" stroke="none"/>
>     <line x1="125" y1="205" x2="125" y2="15" stroke-width="1.4"/>
>     <polygon points="125,15 121,23 129,23" fill="currentColor" stroke="none"/>
>     <line x1="86" y1="106" x2="94" y2="114" stroke-width="2"/>
>     <line x1="94" y1="106" x2="86" y2="114" stroke-width="2"/>
>     <line x1="156" y1="45.4" x2="164" y2="53.4" stroke-width="2"/>
>     <line x1="164" y1="45.4" x2="156" y2="53.4" stroke-width="2"/>
>     <line x1="156" y1="166.6" x2="164" y2="174.6" stroke-width="2"/>
>     <line x1="164" y1="166.6" x2="156" y2="174.6" stroke-width="2"/>
>     <line x1="125" y1="110" x2="160" y2="49.4" stroke-width="1" stroke-dasharray="3,2"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="11">
>     <text x="210" y="128">Re[Z]</text>
>     <text x="133" y="25">Im[Z]</text>
>     <text x="72" y="127">-0,5</text>
>     <text x="199" y="127">1</text>
>     <text x="167" y="48">e^(jπ/3)</text>
>     <text x="167" y="178">e^(-jπ/3)</text>
>   </g>
> </svg>
>
> Do có hai cực nằm ngay trên vòng tròn đơn vị nên điều kiện $|Z_{pk}| < 1$ bị vi phạm.
>
> **Kết luận:** Hệ thống **không ổn định**.

#### Đề bài

**Bài tập 2.27.** Hãy dùng tiêu chuẩn ổn định Jury để xét sự ổn định của các hệ thống có hàm truyền đạt như sau:

- a) $H_1(Z) = \dfrac{Z^{-1} + 2Z^{-2} + 3Z^{-3}}{1 + \frac{1}{2}Z^{-1} + \frac{1}{3}Z^{-2} + \frac{1}{4}Z^{-3}}$
- b) $H_2(Z) = \dfrac{1}{3 + Z^{-1} + Z^{-2} + \frac{1}{2}Z^{-3} + \frac{1}{3}Z^{-4} + Z^{-5}}$

> **Question #1: Tiêu chuẩn Jury câu a ($H_1(Z)$ bậc 3)**
>
> Lập bảng Jury và xét tính ổn định của $H_1(Z) = \frac{Z^{-1} + 2Z^{-2} + 3Z^{-3}}{1 + \frac{1}{2}Z^{-1} + \frac{1}{3}Z^{-2} + \frac{1}{4}Z^{-3}}$.

> **Answer #1: Tiêu chuẩn Jury câu a ($H_1(Z)$ bậc 3)**
>
> Nhân tử và mẫu với $Z^3$ ta được đa thức mẫu bậc $N = 3$ (số lẻ, cần $2N - 3 = 3$ hàng):
>
> $$D(Z) = Z^3 + \frac{1}{2}Z^2 + \frac{1}{3}Z + \frac{1}{4}$$
>
> Các hệ số: $a_0 = 1$, $a_1 = \frac{1}{2}$, $a_2 = \frac{1}{3}$, $a_3 = \frac{1}{4}$.
>
> **Bảng Jury:**
>
> | Hàng | Hệ số 1 | Hệ số 2 | Hệ số 3 | Hệ số 4 |
> |---|---|---|---|---|
> | 1 | $1$ | $\frac{1}{2}$ | $\frac{1}{3}$ | $\frac{1}{4}$ |
> | 2 | $\frac{1}{4}$ | $\frac{1}{3}$ | $\frac{1}{2}$ | $1$ |
> | 3 | $\frac{15}{16}$ | $\frac{5}{12}$ | $\frac{5}{24}$ | |
>
> Trong đó: $c_0 = 1^2 - \left(\frac{1}{4}\right)^2 = \frac{15}{16}$, $c_1 = 1\cdot\frac{1}{2} - \frac{1}{4}\cdot\frac{1}{3} = \frac{5}{12}$, $c_2 = 1\cdot\frac{1}{3} - \frac{1}{4}\cdot\frac{1}{2} = \frac{5}{24}$.
>
> Kiểm tra ba điều kiện Jury:
>
> 1. $D(1) = 1 + \frac{1}{2} + \frac{1}{3} + \frac{1}{4} = \dfrac{25}{12} > 0$ (thỏa).
> 2. $N = 3$ lẻ: $D(-1) = -1 + \frac{1}{2} - \frac{1}{3} + \frac{1}{4} = -\dfrac{7}{12} < 0$ (thỏa).
> 3. $1 > |a_3| = \frac{1}{4}$ (thỏa) và $|c_0| = \frac{15}{16} = 0{,}9375 > |c_2| = \frac{5}{24} \approx 0{,}2083$ (thỏa).
>
> **Kết luận:** Hệ thống **ổn định**.

> **Question #2: Tiêu chuẩn Jury câu b ($H_2(Z)$ bậc 5)**
>
> Lập bảng Jury và xét tính ổn định của $H_2(Z) = \frac{1}{3 + Z^{-1} + Z^{-2} + \frac{1}{2}Z^{-3} + \frac{1}{3}Z^{-4} + Z^{-5}}$.

> **Answer #2: Tiêu chuẩn Jury câu b ($H_2(Z)$ bậc 5)**
>
> Nhân tử và mẫu với $\frac{1}{3}Z^5$ để chuẩn hóa $a_0 = 1$ ($N = 5$ lẻ, cần $2N - 3 = 7$ hàng):
>
> $$D(Z) = Z^5 + \frac{1}{3}Z^4 + \frac{1}{3}Z^3 + \frac{1}{6}Z^2 + \frac{1}{9}Z + \frac{1}{3}$$
>
> **Kiểm tra điều kiện 1 và 2:**
>
> 1. $D(1) = 1 + \frac{1}{3} + \frac{1}{3} + \frac{1}{6} + \frac{1}{9} + \frac{1}{3} = \dfrac{41}{18} > 0$ (thỏa).
> 2. $N = 5$ lẻ: $D(-1) = -1 + \frac{1}{3} - \frac{1}{3} + \frac{1}{6} - \frac{1}{9} + \frac{1}{3} = -\dfrac{11}{18} < 0$ (thỏa).
>
> **Bảng Jury (các hàng lẻ, làm tròn 4 chữ số thập phân):**
>
> | Hàng | Các hệ số | Điều kiện |
> |---|---|---|
> | 1 ($a_i$) | $[1,\; 0{,}3333,\; 0{,}3333,\; 0{,}1667,\; 0{,}1111,\; 0{,}3333]$ | $1 > 0{,}3333$ (thỏa) |
> | 3 ($c_i$) | $[0{,}8889,\; 0{,}2963,\; 0{,}2778,\; 0{,}0556,\; 0]$ | $0{,}8889 > 0$ (thỏa) |
> | 5 ($d_i$) | $[0{,}7901,\; 0{,}2634,\; 0{,}2469,\; 0{,}0494]$ | $0{,}7901 > 0{,}0494$ (thỏa) |
> | 7 ($e_i$) | $[0{,}6219,\; 0{,}1959,\; 0{,}1821]$ | $0{,}6219 > 0{,}1821$ (thỏa) |
>
> *(Mọi phần tử được tính theo công thức $r_i^{(k+1)} = r_0^{(k)} r_i^{(k)} - r_m^{(k)} r_{m-i}^{(k)}$ với $c_4 = \frac{1}{9} - \frac{1}{3}\cdot\frac{1}{3} = 0$.)*
>
> **Kết luận:** Tất cả các điều kiện Jury đều thỏa mãn $\implies$ hệ thống **ổn định**.

#### Đề bài

**Bài tập 2.28.** Hãy dùng tiêu chuẩn ổn định Jury để xét sự ổn định của các hệ thống được mô tả bởi phương trình sai phân sau đây:

- a) $y(n) = 0{,}02\,y(n-1) + 0{,}1\,y(n-2) + 0{,}03\,y(n-3) + 0{,}25\,y(n-4) + 0{,}5\,x(n) + 0{,}3\,x(n-1)$
- b) $y(n) = 0{,}15\,y(n-3) + 0{,}3\,y(n-4) + 0{,}2\,y(n-5) + 0{,}01\,y(n-6) + 0{,}1\,x(n) + 0{,}2\,x(n-1)$

> **Question #1: Tiêu chuẩn Jury câu a (hệ bậc 4)**
>
> Xác định đa thức mẫu $D(Z)$, lập bảng Jury và kết luận tính ổn định cho hệ thống câu a.

> **Answer #1: Tiêu chuẩn Jury câu a (hệ bậc 4)**
>
> Chuyển sang miền $Z$, đa thức mẫu bậc $N = 4$ (số chẵn, cần $2N - 3 = 5$ hàng):
>
> $$D(Z) = Z^4 - 0{,}02Z^3 - 0{,}1Z^2 - 0{,}03Z - 0{,}25$$
>
> 1. $D(1) = 1 - 0{,}02 - 0{,}1 - 0{,}03 - 0{,}25 = 0{,}6 > 0$ (thỏa).
> 2. $N = 4$ chẵn: $D(-1) = 1 + 0{,}02 - 0{,}1 + 0{,}03 - 0{,}25 = 0{,}7 > 0$ (thỏa).
> 3. **Bảng Jury (các hàng lẻ):**
>
> | Hàng | Các hệ số | Điều kiện |
> |---|---|---|
> | 1 ($a_i$) | $[1,\; -0{,}02,\; -0{,}1,\; -0{,}03,\; -0{,}25]$ | $1 > 0{,}25$ (thỏa) |
> | 3 ($c_i$) | $[0{,}9375,\; -0{,}0275,\; -0{,}125,\; -0{,}035]$ | $0{,}9375 > 0{,}035$ (thỏa) |
> | 5 ($d_i$) | $[0{,}8777,\; -0{,}0302,\; -0{,}1182]$ | $0{,}8777 > 0{,}1182$ (thỏa) |
>
> *(Tính nhanh hàng 3: $c_0 = 1 - (-0{,}25)^2 = 0{,}9375$; $c_1 = -0{,}02 - (-0{,}25)(-0{,}03) = -0{,}0275$; $c_2 = -0{,}1 - (-0{,}25)(-0{,}1) = -0{,}125$; $c_3 = -0{,}03 - (-0{,}25)(-0{,}02) = -0{,}035$.)*
>
> **Kết luận:** Hệ thống **ổn định**.

> **Question #2: Tiêu chuẩn Jury câu b (hệ bậc 6)**
>
> Xác định đa thức mẫu $D(Z)$, lập bảng Jury và kết luận tính ổn định cho hệ thống câu b.

> **Answer #2: Tiêu chuẩn Jury câu b (hệ bậc 6)**
>
> Chuyển sang miền $Z$, đa thức mẫu bậc $N = 6$ (số chẵn, cần $2N - 3 = 9$ hàng):
>
> $$D(Z) = Z^6 - 0{,}15Z^3 - 0{,}3Z^2 - 0{,}2Z - 0{,}01$$
>
> 1. $D(1) = 1 - 0{,}15 - 0{,}3 - 0{,}2 - 0{,}01 = 0{,}34 > 0$ (thỏa).
> 2. $N = 6$ chẵn: $D(-1) = 1 + 0{,}15 - 0{,}3 + 0{,}2 - 0{,}01 = 1{,}04 > 0$ (thỏa).
> 3. **Bảng Jury (các hàng lẻ, làm tròn 4 chữ số thập phân):**
>
> | Hàng | Các hệ số | Điều kiện |
> |---|---|---|
> | 1 ($a_i$) | $[1,\; 0,\; 0,\; -0{,}15,\; -0{,}3,\; -0{,}2,\; -0{,}01]$ | $1 > 0{,}01$ (thỏa) |
> | 3 ($c_i$) | $[0{,}9999,\; -0{,}002,\; -0{,}003,\; -0{,}1515,\; -0{,}3,\; -0{,}2]$ | $0{,}9999 > 0{,}2$ (thỏa) |
> | 5 ($d_i$) | $[0{,}9598,\; -0{,}0620,\; -0{,}0333,\; -0{,}1521,\; -0{,}3004]$ | $0{,}9598 > 0{,}3004$ (thỏa) |
> | 7 ($e_i$) | $[0{,}8310,\; -0{,}1052,\; -0{,}0420,\; -0{,}1646]$ | $0{,}8310 > 0{,}1646$ (thỏa) |
> | 9 ($r_i$) | $[0{,}6635,\; -0{,}0943,\; -0{,}0522]$ | $0{,}6635 > 0{,}0522$ (thỏa) |
>
> **Kết luận:** Mọi điều kiện Jury đều thỏa mãn $\implies$ hệ thống **ổn định**.


### Dạng 5: Hàm truyền đạt và độ ổn định từ sơ đồ hệ thống miền Z

#### Đề bài

**Bài tập 2.29.** Hãy tìm hàm truyền đạt $H(Z)$ và xét độ ổn định của các hệ thống có sơ đồ cho trên Hình BT 2.29a và 2.29b.

> **Question #1: Hàm truyền đạt và độ ổn định sơ đồ a (BT 2.29a)**
>
> Tìm $H(Z)$ và xét tính ổn định của hệ thống sau:
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 470 115" width="470" height="115">
>   <g stroke="currentColor" fill="none" stroke-width="1.5">
>     <line x1="20" y1="34" x2="148" y2="34"/>
>     <polygon points="148,34 140,30 140,38" fill="currentColor" stroke="none"/>
>     <circle cx="160" cy="34" r="12"/>
>     <line x1="172" y1="34" x2="318" y2="34"/>
>     <polygon points="318,34 310,30 310,38" fill="currentColor" stroke="none"/>
>     <circle cx="330" cy="34" r="12"/>
>     <line x1="342" y1="34" x2="450" y2="34"/>
>     <polygon points="450,34 442,30 442,38" fill="currentColor" stroke="none"/>
>     <line x1="78" y1="34" x2="78" y2="88"/>
>     <line x1="78" y1="88" x2="96" y2="88"/>
>     <rect x="96" y="75" width="38" height="26"/>
>     <line x1="134" y1="88" x2="160" y2="88"/>
>     <line x1="160" y1="88" x2="160" y2="74"/>
>     <polygon points="150,74 170,74 160,57"/>
>     <line x1="160" y1="57" x2="160" y2="46"/>
>     <line x1="248" y1="34" x2="248" y2="88"/>
>     <line x1="248" y1="88" x2="266" y2="88"/>
>     <rect x="266" y="75" width="38" height="26"/>
>     <line x1="304" y1="88" x2="330" y2="88"/>
>     <line x1="330" y1="88" x2="330" y2="74"/>
>     <polygon points="320,74 340,74 330,57"/>
>     <line x1="330" y1="57" x2="330" y2="46"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="11" text-anchor="middle">
>     <text x="45" y="52">X(Z)</text>
>     <text x="415" y="52">Y(Z)</text>
>     <text x="115" y="92">Z⁻¹</text>
>     <text x="285" y="92">Z⁻¹</text>
>     <text x="178" y="68">-1</text>
>     <text x="348" y="68">-1</text>
>     <text x="160" y="39" font-size="15">+</text>
>     <text x="330" y="39" font-size="15">+</text>
>   </g>
> </svg>

> **Answer #1: Hàm truyền đạt và độ ổn định sơ đồ a (BT 2.29a)**
>
> Hệ gồm hai khâu không đệ quy (FIR) giống hệt nhau ghép nối tiếp, mỗi khâu có hàm truyền đạt $H_1(Z) = H_2(Z) = 1 - Z^{-1}$.
>
> $$H(Z) = (1 - Z^{-1})^2 = 1 - 2Z^{-1} + Z^{-2} = \frac{(Z - 1)^2}{Z^2}$$
>
> - **Các điểm cực:** cực kép tại $Z_{p1,2} = 0$ ($|0| < 1$).
> - **Các điểm không:** không kép tại $Z_{01,2} = 1$.
>
> **Kết luận:** Hệ thống **ổn định** (hệ FIR luôn ổn định).

> **Question #2: Hàm truyền đạt và độ ổn định sơ đồ b (BT 2.29b)**
>
> Tìm $H(Z)$ và xét tính ổn định của hệ thống sau:
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 540 165" width="540" height="165">
>   <g stroke="currentColor" fill="none" stroke-width="1.5">
>     <line x1="15" y1="28" x2="150" y2="28"/>
>     <circle cx="162" cy="28" r="12"/>
>     <line x1="174" y1="28" x2="294" y2="28"/>
>     <circle cx="306" cy="28" r="12"/>
>     <line x1="318" y1="28" x2="352" y2="28"/>
>     <circle cx="364" cy="28" r="12"/>
>     <line x1="376" y1="28" x2="520" y2="28"/>
>     <polygon points="520,28 512,24 512,32" fill="currentColor" stroke="none"/>
>     <line x1="65" y1="28" x2="65" y2="140"/>
>     <rect x="47" y="44" width="36" height="24"/>
>     <rect x="47" y="98" width="36" height="24"/>
>     <line x1="65" y1="84" x2="108" y2="84"/>
>     <polygon points="108,75 108,93 125,84"/>
>     <line x1="125" y1="84" x2="150" y2="84"/>
>     <circle cx="162" cy="84" r="12"/>
>     <line x1="162" y1="72" x2="162" y2="40"/>
>     <line x1="65" y1="140" x2="108" y2="140"/>
>     <polygon points="108,131 108,149 125,140"/>
>     <line x1="125" y1="140" x2="162" y2="140"/>
>     <line x1="162" y1="140" x2="162" y2="96"/>
>     <line x1="215" y1="28" x2="215" y2="84"/>
>     <rect x="197" y="44" width="36" height="24"/>
>     <line x1="215" y1="84" x2="254" y2="84"/>
>     <polygon points="254,75 254,93 271,84"/>
>     <line x1="271" y1="84" x2="306" y2="84"/>
>     <line x1="306" y1="84" x2="306" y2="40"/>
>     <line x1="472" y1="28" x2="472" y2="140"/>
>     <rect x="454" y="44" width="36" height="24"/>
>     <rect x="454" y="98" width="36" height="24"/>
>     <line x1="472" y1="84" x2="424" y2="84"/>
>     <polygon points="424,75 424,93 407,84"/>
>     <line x1="407" y1="84" x2="376" y2="84"/>
>     <circle cx="364" cy="84" r="12"/>
>     <line x1="364" y1="72" x2="364" y2="40"/>
>     <line x1="472" y1="140" x2="424" y2="140"/>
>     <polygon points="424,131 424,149 407,140"/>
>     <line x1="407" y1="140" x2="364" y2="140"/>
>     <line x1="364" y1="140" x2="364" y2="96"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="11" text-anchor="middle">
>     <text x="36" y="46">X(Z)</text>
>     <text x="500" y="46">Y(Z)</text>
>     <text x="65" y="60">Z⁻¹</text>
>     <text x="65" y="114">Z⁻¹</text>
>     <text x="116" y="70">2</text>
>     <text x="116" y="126">3</text>
>     <text x="215" y="60">Z⁻¹</text>
>     <text x="262" y="70">4</text>
>     <text x="472" y="60">Z⁻¹</text>
>     <text x="472" y="114">Z⁻¹</text>
>     <text x="415" y="70">-1</text>
>     <text x="415" y="158">-2</text>
>     <text x="162" y="33" font-size="15">+</text>
>     <text x="162" y="89" font-size="15">+</text>
>     <text x="306" y="33" font-size="15">+</text>
>     <text x="364" y="33" font-size="15">+</text>
>     <text x="364" y="89" font-size="15">+</text>
>   </g>
> </svg>

> **Answer #2: Hàm truyền đạt và độ ổn định sơ đồ b (BT 2.29b)**
>
> Sơ đồ gồm $3$ khâu ghép nối tiếp:
>
> - Khâu 1: $H_1(Z) = 1 + 2Z^{-1} + 3Z^{-2}$
> - Khâu 2: $H_2(Z) = 1 + 4Z^{-1}$
> - Khâu 3 (đệ quy): $H_3(Z) = \dfrac{1}{1 + Z^{-1} + 2Z^{-2}}$
>
> Hàm truyền đạt toàn hệ thống:
>
> $$H(Z) = \frac{(1 + 2Z^{-1} + 3Z^{-2})(1 + 4Z^{-1})}{1 + Z^{-1} + 2Z^{-2}} = \frac{1 + 6Z^{-1} + 11Z^{-2} + 12Z^{-3}}{1 + Z^{-1} + 2Z^{-2}}$$
>
> **Xét độ ổn định:** đa thức mẫu $D(Z) = Z^2 + Z + 2$ có $a_2 = 2$. Theo điều kiện Jury bậc $2$: $|a_2| = 2 > 1$ (hai cực phức $Z_{p1,2} = \frac{-1 \pm j\sqrt{7}}{2}$ có $|Z_{p1,2}| = \sqrt{2} > 1$, nằm ngoài vòng tròn đơn vị).
>
> **Kết luận:** Hệ thống **không ổn định**.

#### Đề bài

**Bài tập 2.30.** Hãy tìm hàm truyền đạt $H(Z)$ của các hệ thống có sơ đồ cho trên Hình BT 2.30a, b, c.

> **Question #1: Hàm truyền đạt sơ đồ a (BT 2.30a)**
>
> Tìm hàm truyền đạt $H(Z) = \frac{Y(Z)}{X(Z)}$ của sơ đồ hệ thống dưới đây:
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 540 205" width="540" height="205">
>   <g stroke="currentColor" fill="none" stroke-width="1.5">
>     <line x1="15" y1="28" x2="96" y2="28"/>
>     <circle cx="108" cy="28" r="12"/>
>     <line x1="120" y1="28" x2="294" y2="28"/>
>     <circle cx="306" cy="28" r="12"/>
>     <line x1="318" y1="28" x2="466" y2="28"/>
>     <circle cx="478" cy="28" r="12"/>
>     <line x1="490" y1="28" x2="528" y2="28"/>
>     <polygon points="528,28 520,24 520,32" fill="currentColor" stroke="none"/>
>     <line x1="200" y1="28" x2="200" y2="66"/>
>     <line x1="200" y1="66" x2="188" y2="66"/>
>     <rect x="150" y="53" width="38" height="26"/>
>     <line x1="150" y1="66" x2="142" y2="66"/>
>     <polygon points="142,57 142,75 125,66"/>
>     <line x1="125" y1="66" x2="108" y2="66"/>
>     <line x1="108" y1="66" x2="108" y2="40"/>
>     <line x1="56" y1="28" x2="56" y2="100"/>
>     <line x1="56" y1="100" x2="244" y2="100"/>
>     <circle cx="256" cy="100" r="12"/>
>     <line x1="268" y1="100" x2="306" y2="100"/>
>     <line x1="306" y1="100" x2="306" y2="40"/>
>     <line x1="112" y1="100" x2="112" y2="186"/>
>     <rect x="94" y="110" width="36" height="22"/>
>     <rect x="94" y="154" width="36" height="22"/>
>     <line x1="112" y1="142" x2="182" y2="142"/>
>     <polygon points="182,134 182,150 198,142"/>
>     <line x1="198" y1="142" x2="244" y2="142"/>
>     <circle cx="256" cy="142" r="12"/>
>     <line x1="256" y1="130" x2="256" y2="112"/>
>     <line x1="112" y1="186" x2="182" y2="186"/>
>     <polygon points="182,178 182,194 198,186"/>
>     <line x1="198" y1="186" x2="256" y2="186"/>
>     <line x1="256" y1="186" x2="256" y2="154"/>
>     <line x1="366" y1="28" x2="366" y2="186"/>
>     <rect x="348" y="42" width="36" height="22"/>
>     <rect x="348" y="92" width="36" height="22"/>
>     <rect x="348" y="142" width="36" height="22"/>
>     <line x1="366" y1="78" x2="412" y2="78"/>
>     <polygon points="412,70 412,86 428,78"/>
>     <line x1="428" y1="78" x2="466" y2="78"/>
>     <circle cx="478" cy="78" r="12"/>
>     <line x1="478" y1="66" x2="478" y2="40"/>
>     <line x1="366" y1="128" x2="412" y2="128"/>
>     <polygon points="412,120 412,136 428,128"/>
>     <line x1="428" y1="128" x2="466" y2="128"/>
>     <circle cx="478" cy="128" r="12"/>
>     <line x1="478" y1="116" x2="478" y2="90"/>
>     <line x1="366" y1="186" x2="412" y2="186"/>
>     <polygon points="412,178 412,194 428,186"/>
>     <line x1="428" y1="186" x2="478" y2="186"/>
>     <line x1="478" y1="186" x2="478" y2="140"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="11" text-anchor="middle">
>     <text x="34" y="46">X(Z)</text>
>     <text x="510" y="46">Y(Z)</text>
>     <text x="169" y="70">Z⁻¹</text>
>     <text x="134" y="51">-a₁</text>
>     <text x="112" y="125">Z⁻¹</text>
>     <text x="112" y="169">Z⁻¹</text>
>     <text x="190" y="130">b₁</text>
>     <text x="190" y="174">b₂</text>
>     <text x="366" y="57">Z⁻¹</text>
>     <text x="366" y="107">Z⁻¹</text>
>     <text x="366" y="157">Z⁻¹</text>
>     <text x="420" y="66">b'₁</text>
>     <text x="420" y="116">b'₂</text>
>     <text x="420" y="174">b'₃</text>
>     <text x="108" y="33" font-size="15">+</text>
>     <text x="306" y="33" font-size="15">+</text>
>     <text x="256" y="105" font-size="15">+</text>
>     <text x="256" y="147" font-size="15">+</text>
>     <text x="478" y="33" font-size="15">+</text>
>     <text x="478" y="83" font-size="15">+</text>
>     <text x="478" y="133" font-size="15">+</text>
>   </g>
> </svg>

> **Answer #1: Hàm truyền đạt sơ đồ a (BT 2.30a)**
>
> Tách sơ đồ thành hai khâu ghép nối tiếp:
>
> - **Khâu trái** gồm hai nhánh song song cộng lại:
>   - Nhánh trên (đệ quy bậc $1$): $H_{1a}(Z) = \dfrac{1}{1 + a_1 Z^{-1}}$.
>   - Nhánh dưới (không đệ quy bậc $2$): $H_{1b}(Z) = 1 + b_1 Z^{-1} + b_2 Z^{-2}$.
> - **Khâu phải** (không đệ quy bậc $3$): $H_2(Z) = 1 + b'_1 Z^{-1} + b'_2 Z^{-2} + b'_3 Z^{-3}$.
>
> Hàm truyền đạt toàn hệ thống:
>
> $$H(Z) = \left(\frac{1}{1 + a_1 Z^{-1}} + 1 + b_1 Z^{-1} + b_2 Z^{-2}\right)\left(1 + b'_1 Z^{-1} + b'_2 Z^{-2} + b'_3 Z^{-3}\right)$$

> **Question #2: Hàm truyền đạt sơ đồ b (BT 2.30b)**
>
> Tìm hàm truyền đạt $H(Z) = \frac{Y(Z)}{X(Z)}$ của sơ đồ hệ thống dưới đây:
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 540 205" width="540" height="205">
>   <g stroke="currentColor" fill="none" stroke-width="1.5">
>     <line x1="15" y1="28" x2="112" y2="28"/>
>     <polygon points="112,20 112,36 128,28"/>
>     <line x1="128" y1="28" x2="196" y2="28"/>
>     <circle cx="208" cy="28" r="12"/>
>     <line x1="220" y1="28" x2="262" y2="28"/>
>     <circle cx="274" cy="28" r="12"/>
>     <line x1="286" y1="28" x2="458" y2="28"/>
>     <circle cx="470" cy="28" r="12"/>
>     <line x1="482" y1="28" x2="528" y2="28"/>
>     <polygon points="528,28 520,24 520,32" fill="currentColor" stroke="none"/>
>     <line x1="68" y1="28" x2="68" y2="78"/>
>     <rect x="50" y="42" width="36" height="22"/>
>     <line x1="68" y1="78" x2="112" y2="78"/>
>     <polygon points="112,70 112,86 128,78"/>
>     <line x1="128" y1="78" x2="208" y2="78"/>
>     <line x1="208" y1="78" x2="208" y2="40"/>
>     <line x1="398" y1="28" x2="398" y2="112"/>
>     <rect x="380" y="38" width="36" height="22"/>
>     <rect x="380" y="80" width="36" height="22"/>
>     <line x1="398" y1="68" x2="342" y2="68"/>
>     <polygon points="342,60 342,76 326,68"/>
>     <line x1="326" y1="68" x2="286" y2="68"/>
>     <circle cx="274" cy="68" r="12"/>
>     <line x1="274" y1="56" x2="274" y2="40"/>
>     <line x1="398" y1="112" x2="342" y2="112"/>
>     <polygon points="342,104 342,120 326,112"/>
>     <line x1="326" y1="112" x2="274" y2="112"/>
>     <line x1="274" y1="112" x2="274" y2="80"/>
>     <line x1="42" y1="28" x2="42" y2="128"/>
>     <line x1="42" y1="128" x2="262" y2="128"/>
>     <circle cx="274" cy="128" r="12"/>
>     <line x1="286" y1="128" x2="470" y2="128"/>
>     <line x1="470" y1="128" x2="470" y2="40"/>
>     <line x1="138" y1="128" x2="138" y2="190"/>
>     <rect x="120" y="136" width="36" height="20"/>
>     <rect x="120" y="166" width="36" height="20"/>
>     <line x1="138" y1="160" x2="196" y2="160"/>
>     <polygon points="196,153 196,167 210,160"/>
>     <line x1="210" y1="160" x2="262" y2="160"/>
>     <circle cx="274" cy="160" r="12"/>
>     <line x1="274" y1="148" x2="274" y2="140"/>
>     <line x1="138" y1="190" x2="196" y2="190"/>
>     <polygon points="196,183 196,197 210,190"/>
>     <line x1="210" y1="190" x2="274" y2="190"/>
>     <line x1="274" y1="190" x2="274" y2="172"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="11" text-anchor="middle">
>     <text x="27" y="45">X(Z)</text>
>     <text x="510" y="45">Y(Z)</text>
>     <text x="120" y="16">b₀</text>
>     <text x="120" y="66">b₁</text>
>     <text x="68" y="57">Z⁻¹</text>
>     <text x="398" y="53">Z⁻¹</text>
>     <text x="398" y="95">Z⁻¹</text>
>     <text x="334" y="56">-a₁</text>
>     <text x="334" y="100">-a₂</text>
>     <text x="138" y="150">Z⁻¹</text>
>     <text x="138" y="180">Z⁻¹</text>
>     <text x="203" y="149">b'₁</text>
>     <text x="203" y="179">b'₂</text>
>     <text x="208" y="33" font-size="15">+</text>
>     <text x="274" y="33" font-size="15">+</text>
>     <text x="274" y="73" font-size="15">+</text>
>     <text x="470" y="33" font-size="15">+</text>
>     <text x="274" y="133" font-size="15">+</text>
>     <text x="274" y="165" font-size="15">+</text>
>   </g>
> </svg>

> **Answer #2: Hàm truyền đạt sơ đồ b (BT 2.30b)**
>
> Sơ đồ gồm hai nhánh song song cộng nhau tại bộ cộng ngõ ra:
>
> - **Nhánh trên** là ghép nối tiếp của khâu FIR $(b_0 + b_1 Z^{-1})$ và khâu đệ quy bậc $2$ $\dfrac{1}{1 + a_1 Z^{-1} + a_2 Z^{-2}}$:
>
> $$H_1(Z) = \frac{b_0 + b_1 Z^{-1}}{1 + a_1 Z^{-1} + a_2 Z^{-2}}$$
>
> - **Nhánh dưới** là khâu FIR bậc $2$:
>
> $$H_2(Z) = 1 + b'_1 Z^{-1} + b'_2 Z^{-2}$$
>
> Hàm truyền đạt toàn hệ thống:
>
> $$H(Z) = \frac{b_0 + b_1 Z^{-1}}{1 + a_1 Z^{-1} + a_2 Z^{-2}} + 1 + b'_1 Z^{-1} + b'_2 Z^{-2}$$

> **Question #3: Hàm truyền đạt sơ đồ c (BT 2.30c)**
>
> Tìm hàm truyền đạt $H(Z) = \frac{Y(Z)}{X(Z)}$ của sơ đồ hệ thống dưới đây *(chú ý các khối trễ nối tiếp ở nhánh phản hồi trái lần lượt là $Z^{-1}, Z^{-2}, Z^{-3}$)*:
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 540 235" width="540" height="235">
>   <g stroke="currentColor" fill="none" stroke-width="1.5">
>     <line x1="15" y1="54" x2="72" y2="54"/>
>     <circle cx="84" cy="54" r="12"/>
>     <line x1="96" y1="54" x2="128" y2="54"/>
>     <rect x="128" y="42" width="32" height="24"/>
>     <line x1="160" y1="54" x2="180" y2="54"/>
>     <polygon points="180,45 180,63 196,54"/>
>     <line x1="196" y1="54" x2="262" y2="54"/>
>     <circle cx="274" cy="54" r="12"/>
>     <line x1="48" y1="54" x2="48" y2="24"/>
>     <line x1="48" y1="24" x2="128" y2="24"/>
>     <rect x="128" y="12" width="32" height="24"/>
>     <line x1="160" y1="24" x2="180" y2="24"/>
>     <polygon points="180,15 180,33 196,24"/>
>     <line x1="196" y1="24" x2="274" y2="24"/>
>     <line x1="274" y1="24" x2="274" y2="42"/>
>     <line x1="226" y1="54" x2="226" y2="220"/>
>     <rect x="208" y="102" width="36" height="22"/>
>     <rect x="208" y="148" width="36" height="22"/>
>     <rect x="208" y="192" width="36" height="22"/>
>     <line x1="226" y1="92" x2="152" y2="92"/>
>     <polygon points="152,84 152,100 136,92"/>
>     <line x1="136" y1="92" x2="96" y2="92"/>
>     <circle cx="84" cy="92" r="12"/>
>     <line x1="84" y1="80" x2="84" y2="66"/>
>     <line x1="226" y1="136" x2="152" y2="136"/>
>     <polygon points="152,128 152,144 136,136"/>
>     <line x1="136" y1="136" x2="96" y2="136"/>
>     <circle cx="84" cy="136" r="12"/>
>     <line x1="84" y1="124" x2="84" y2="104"/>
>     <line x1="226" y1="180" x2="152" y2="180"/>
>     <polygon points="152,172 152,188 136,180"/>
>     <line x1="136" y1="180" x2="96" y2="180"/>
>     <circle cx="84" cy="180" r="12"/>
>     <line x1="84" y1="168" x2="84" y2="148"/>
>     <line x1="226" y1="220" x2="152" y2="220"/>
>     <polygon points="152,212 152,228 136,220"/>
>     <line x1="136" y1="220" x2="84" y2="220"/>
>     <line x1="84" y1="220" x2="84" y2="192"/>
>     <line x1="286" y1="54" x2="338" y2="54"/>
>     <circle cx="350" cy="54" r="12"/>
>     <line x1="362" y1="54" x2="394" y2="54"/>
>     <rect x="394" y="42" width="32" height="24"/>
>     <line x1="426" y1="54" x2="478" y2="54"/>
>     <circle cx="490" cy="54" r="12"/>
>     <line x1="502" y1="54" x2="532" y2="54"/>
>     <polygon points="532,54 524,50 524,58" fill="currentColor" stroke="none"/>
>     <line x1="312" y1="54" x2="312" y2="24"/>
>     <line x1="312" y1="24" x2="490" y2="24"/>
>     <line x1="490" y1="24" x2="490" y2="42"/>
>     <line x1="452" y1="54" x2="452" y2="146"/>
>     <rect x="436" y="66" width="32" height="22"/>
>     <rect x="436" y="114" width="32" height="22"/>
>     <line x1="452" y1="100" x2="404" y2="100"/>
>     <polygon points="404,92 404,108 388,100"/>
>     <line x1="388" y1="100" x2="362" y2="100"/>
>     <circle cx="350" cy="100" r="12"/>
>     <line x1="350" y1="88" x2="350" y2="66"/>
>     <line x1="452" y1="146" x2="404" y2="146"/>
>     <polygon points="404,138 404,154 388,146"/>
>     <line x1="388" y1="146" x2="350" y2="146"/>
>     <line x1="350" y1="146" x2="350" y2="112"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="10.5" text-anchor="middle">
>     <text x="27" y="70">X(Z)</text>
>     <text x="516" y="70">Y(Z)</text>
>     <text x="144" y="28">Z⁻¹</text>
>     <text x="188" y="12">b'₀</text>
>     <text x="144" y="58">Z⁻¹</text>
>     <text x="188" y="42">b'₁</text>
>     <text x="226" y="117">Z⁻¹</text>
>     <text x="226" y="163">Z⁻²</text>
>     <text x="226" y="207">Z⁻³</text>
>     <text x="144" y="81">b₀</text>
>     <text x="144" y="125">b₁</text>
>     <text x="144" y="169">b₂</text>
>     <text x="144" y="209">b₃</text>
>     <text x="410" y="58">Z⁻¹</text>
>     <text x="452" y="81">Z⁻¹</text>
>     <text x="452" y="129">Z⁻¹</text>
>     <text x="396" y="88">-a₁</text>
>     <text x="396" y="134">-a₂</text>
>     <text x="84" y="59" font-size="14">+</text>
>     <text x="84" y="97" font-size="14">+</text>
>     <text x="84" y="141" font-size="14">+</text>
>     <text x="84" y="185" font-size="14">+</text>
>     <text x="274" y="59" font-size="14">+</text>
>     <text x="350" y="59" font-size="14">+</text>
>     <text x="350" y="105" font-size="14">+</text>
>     <text x="490" y="59" font-size="14">+</text>
>   </g>
> </svg>

> **Answer #3: Hàm truyền đạt sơ đồ c (BT 2.30c)**
>
> Tách sơ đồ thành hai khâu ghép nối tiếp $H(Z) = H_1(Z)\cdot H_2(Z)$:
>
> - **Khâu trái $H_1(Z)$:**
>   - Nhánh vượt trên cùng: $b'_0 Z^{-1}$.
>   - Vòng phản hồi chính: nhánh thuận là $b'_1 Z^{-1}$; nhánh phản hồi từ sau $b'_1$ đi qua chuỗi trễ nối tiếp $Z^{-1}, Z^{-2}, Z^{-3}$ nên tổng trễ tại các điểm lấy tín hiệu $b_0, b_1, b_2, b_3$ lần lượt là $1,\; Z^{-1},\; Z^{-3},\; Z^{-6}$:
>
> $$F_1(Z) = b_0 + b_1 Z^{-1} + b_2 Z^{-3} + b_3 Z^{-6}$$
>
> Suy ra:
>
> $$H_1(Z) = b'_0 Z^{-1} + \frac{b'_1 Z^{-1}}{1 - b'_1 Z^{-1} F_1(Z)} = b'_0 Z^{-1} + \frac{b'_1 Z^{-1}}{1 - b'_1\left(b_0 Z^{-1} + b_1 Z^{-2} + b_2 Z^{-4} + b_3 Z^{-7}\right)}$$
>
> - **Khâu phải $H_2(Z)$:** nhánh vượt thẳng bằng $1$ song song với vòng phản hồi có nhánh thuận $Z^{-1}$ và nhánh phản hồi $-a_1 Z^{-1} - a_2 Z^{-2}$:
>
> $$H_2(Z) = 1 + \frac{Z^{-1}}{1 - Z^{-1}(-a_1 Z^{-1} - a_2 Z^{-2})} = 1 + \frac{Z^{-1}}{1 + a_1 Z^{-2} + a_2 Z^{-3}}$$
>
> **Kết luận:**
>
> $$H(Z) = \left[b'_0 Z^{-1} + \frac{b'_1 Z^{-1}}{1 - b'_1\left(b_0 Z^{-1} + b_1 Z^{-2} + b_2 Z^{-4} + b_3 Z^{-7}\right)}\right]\left(1 + \frac{Z^{-1}}{1 + a_1 Z^{-2} + a_2 Z^{-3}}\right)$$

#### Đề bài

**Bài tập 2.31.** Hãy tìm hàm truyền đạt $H(Z)$ và dùng tiêu chuẩn ổn định Jury để xét sự ổn định của các hệ thống rời rạc có sơ đồ cho trên Hình BT 2.31a và 2.31b.

> **Question #1: Hàm truyền đạt và xét Jury sơ đồ a (BT 2.31a)**
>
> Tìm $H(Z)$ và áp dụng tiêu chuẩn Jury xét độ ổn định của hệ thống dưới đây:
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 510 235" width="510" height="235">
>   <g stroke="currentColor" fill="none" stroke-width="1.5">
>     <line x1="15" y1="30" x2="96" y2="30"/>
>     <circle cx="108" cy="30" r="12"/>
>     <line x1="120" y1="30" x2="210" y2="30"/>
>     <circle cx="222" cy="30" r="12"/>
>     <line x1="234" y1="30" x2="314" y2="30"/>
>     <circle cx="326" cy="30" r="12"/>
>     <line x1="338" y1="30" x2="490" y2="30"/>
>     <polygon points="490,30 482,26 482,34" fill="currentColor" stroke="none"/>
>     <line x1="138" y1="30" x2="138" y2="112"/>
>     <rect x="120" y="42" width="36" height="22"/>
>     <rect x="120" y="80" width="36" height="22"/>
>     <line x1="138" y1="72" x2="174" y2="72"/>
>     <polygon points="174,64 174,80 189,72"/>
>     <line x1="189" y1="72" x2="210" y2="72"/>
>     <circle cx="222" cy="72" r="12"/>
>     <line x1="222" y1="60" x2="222" y2="42"/>
>     <line x1="138" y1="112" x2="174" y2="112"/>
>     <polygon points="174,104 174,120 189,112"/>
>     <line x1="189" y1="112" x2="222" y2="112"/>
>     <line x1="222" y1="112" x2="222" y2="84"/>
>     <line x1="274" y1="30" x2="274" y2="218"/>
>     <line x1="274" y1="142" x2="120" y2="142"/>
>     <circle cx="108" cy="142" r="12"/>
>     <line x1="108" y1="130" x2="108" y2="42"/>
>     <rect x="256" y="152" width="36" height="22"/>
>     <rect x="256" y="192" width="36" height="22"/>
>     <line x1="274" y1="182" x2="206" y2="182"/>
>     <polygon points="206,174 206,190 190,182"/>
>     <line x1="190" y1="182" x2="120" y2="182"/>
>     <circle cx="108" cy="182" r="12"/>
>     <line x1="108" y1="170" x2="108" y2="154"/>
>     <line x1="274" y1="218" x2="108" y2="218"/>
>     <line x1="108" y1="218" x2="108" y2="194"/>
>     <line x1="422" y1="30" x2="422" y2="88"/>
>     <rect x="404" y="46" width="36" height="22"/>
>     <line x1="422" y1="88" x2="386" y2="88"/>
>     <polygon points="386,80 386,96 370,88"/>
>     <line x1="370" y1="88" x2="326" y2="88"/>
>     <line x1="326" y1="88" x2="326" y2="42"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="11" text-anchor="middle">
>     <text x="48" y="48">X(Z)</text>
>     <text x="462" y="48">Y(Z)</text>
>     <text x="138" y="57">Z⁻¹</text>
>     <text x="138" y="95">Z⁻¹</text>
>     <text x="181" y="61">2</text>
>     <text x="181" y="101">3</text>
>     <text x="274" y="167">Z⁻¹</text>
>     <text x="274" y="207">Z⁻¹</text>
>     <text x="198" y="170">4</text>
>     <text x="422" y="61">Z⁻¹</text>
>     <text x="378" y="108">0,5</text>
>     <text x="108" y="35" font-size="15">+</text>
>     <text x="222" y="35" font-size="15">+</text>
>     <text x="222" y="77" font-size="15">+</text>
>     <text x="108" y="147" font-size="15">+</text>
>     <text x="108" y="187" font-size="15">+</text>
>     <text x="326" y="35" font-size="15">+</text>
>   </g>
> </svg>

> **Answer #1: Hàm truyền đạt và xét Jury sơ đồ a (BT 2.31a)**
>
> Tách sơ đồ thành hai khâu ghép nối tiếp $H(Z) = H_1(Z)\cdot H_2(Z)$:
>
> - **Khâu trái:** vòng phản hồi dương với nhánh thuận $G(Z) = 1 + 2Z^{-1} + 3Z^{-2}$ và nhánh phản hồi $F(Z) = 1 + 4Z^{-1} + Z^{-2}$:
>
> $$H_1(Z) = \frac{G(Z)}{1 - G(Z)F(Z)} = \frac{1 + 2Z^{-1} + 3Z^{-2}}{1 - (1 + 2Z^{-1} + 3Z^{-2})(1 + 4Z^{-1} + Z^{-2})}$$
>
> Khai triển mẫu: $(1 + 2Z^{-1} + 3Z^{-2})(1 + 4Z^{-1} + Z^{-2}) = 1 + 6Z^{-1} + 12Z^{-2} + 14Z^{-3} + 3Z^{-4}$. Do đó:
>
> $$H_1(Z) = \frac{1 + 2Z^{-1} + 3Z^{-2}}{-6Z^{-1} - 12Z^{-2} - 14Z^{-3} - 3Z^{-4}} = -\frac{Z(Z^2 + 2Z + 3)}{6Z^3 + 12Z^2 + 14Z + 3}$$
>
> - **Khâu phải:** $H_2(Z) = \dfrac{1}{1 - 0{,}5Z^{-1}} = \dfrac{Z}{Z - 0{,}5}$ (có cực $Z = 0{,}5$ ổn định).
>
> **Xét ổn định Jury cho $H_1(Z)$:** chuẩn hóa đa thức mẫu bậc $N = 3$ (lẻ, cần $2N - 3 = 3$ hàng):
>
> $$D_1(Z) = Z^3 + 2Z^2 + \frac{7}{3}Z + \frac{1}{2}$$
>
> 1. $D_1(1) = 1 + 2 + \frac{7}{3} + \frac{1}{2} = \dfrac{35}{6} > 0$ (thỏa).
> 2. $N = 3$ lẻ: $D_1(-1) = -1 + 2 - \frac{7}{3} + \frac{1}{2} = -\dfrac{5}{6} < 0$ (thỏa).
> 3. **Bảng Jury:**
>    - $|a_3| = \frac{1}{2} < 1$ (thỏa).
>    - Hàng 3: $c_0 = 1 - \left(\frac{1}{2}\right)^2 = 0{,}75$; $c_1 = 2 - \frac{1}{2}\cdot\frac{7}{3} = \frac{5}{6} \approx 0{,}8333$; $c_2 = \frac{7}{3} - \frac{1}{2}\cdot 2 = \frac{4}{3} \approx 1{,}3333$.
>    - Kiểm tra $|c_0| > |c_2|$: $|0{,}75| < |1{,}3333|$ $\implies$ **vi phạm**!
>
> **Kết luận:** Hệ thống **không ổn định** (có điểm cực nằm ngoài vòng tròn đơn vị; đồng thời do vòng phản hồi có nhánh không trễ nên mẫu có thừa số $Z^{-1}$ làm xuất hiện nhân tử dịch sớm $Z$ trên tử).

> **Question #2: Hàm truyền đạt và xét Jury sơ đồ b (BT 2.31b)**
>
> Tìm $H(Z)$ và áp dụng tiêu chuẩn Jury xét độ ổn định của hệ thống dưới đây:
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 520 315" width="520" height="315">
>   <g stroke="currentColor" fill="none" stroke-width="1.5">
>     <line x1="15" y1="28" x2="72" y2="28"/>
>     <circle cx="84" cy="28" r="12"/>
>     <line x1="96" y1="28" x2="228" y2="28"/>
>     <circle cx="240" cy="28" r="12"/>
>     <line x1="252" y1="28" x2="294" y2="28"/>
>     <circle cx="306" cy="28" r="12"/>
>     <line x1="318" y1="28" x2="500" y2="28"/>
>     <polygon points="500,28 492,24 492,32" fill="currentColor" stroke="none"/>
>     <line x1="168" y1="28" x2="168" y2="152"/>
>     <rect x="150" y="38" width="36" height="20"/>
>     <rect x="150" y="80" width="36" height="20"/>
>     <rect x="150" y="122" width="36" height="20"/>
>     <line x1="168" y1="68" x2="132" y2="68"/>
>     <polygon points="132,60 132,76 116,68"/>
>     <line x1="116" y1="68" x2="96" y2="68"/>
>     <circle cx="84" cy="68" r="12"/>
>     <line x1="84" y1="56" x2="84" y2="40"/>
>     <line x1="168" y1="110" x2="132" y2="110"/>
>     <polygon points="132,102 132,118 116,110"/>
>     <line x1="116" y1="110" x2="96" y2="110"/>
>     <circle cx="84" cy="110" r="12"/>
>     <line x1="84" y1="98" x2="84" y2="80"/>
>     <line x1="168" y1="152" x2="132" y2="152"/>
>     <polygon points="132,144 132,160 116,152"/>
>     <line x1="116" y1="152" x2="84" y2="152"/>
>     <line x1="84" y1="152" x2="84" y2="122"/>
>     <line x1="398" y1="28" x2="398" y2="152"/>
>     <rect x="380" y="38" width="36" height="20"/>
>     <rect x="380" y="80" width="36" height="20"/>
>     <rect x="380" y="122" width="36" height="20"/>
>     <line x1="398" y1="68" x2="360" y2="68"/>
>     <polygon points="360,60 360,76 344,68"/>
>     <line x1="344" y1="68" x2="318" y2="68"/>
>     <circle cx="306" cy="68" r="12"/>
>     <line x1="306" y1="56" x2="306" y2="40"/>
>     <line x1="398" y1="110" x2="360" y2="110"/>
>     <polygon points="360,102 360,118 344,110"/>
>     <line x1="344" y1="110" x2="318" y2="110"/>
>     <circle cx="306" cy="110" r="12"/>
>     <line x1="306" y1="98" x2="306" y2="80"/>
>     <line x1="398" y1="152" x2="360" y2="152"/>
>     <polygon points="360,144 360,160 344,152"/>
>     <line x1="344" y1="152" x2="306" y2="152"/>
>     <line x1="306" y1="152" x2="306" y2="122"/>
>     <line x1="452" y1="28" x2="452" y2="180"/>
>     <line x1="452" y1="180" x2="442" y2="180"/>
>     <circle cx="430" cy="180" r="12"/>
>     <line x1="418" y1="180" x2="240" y2="180"/>
>     <line x1="240" y1="180" x2="240" y2="40"/>
>     <line x1="316" y1="180" x2="316" y2="300"/>
>     <rect x="298" y="192" width="36" height="20"/>
>     <rect x="298" y="232" width="36" height="20"/>
>     <rect x="298" y="272" width="36" height="20"/>
>     <line x1="316" y1="222" x2="364" y2="222"/>
>     <polygon points="364,214 364,230 380,222"/>
>     <line x1="380" y1="222" x2="418" y2="222"/>
>     <circle cx="430" cy="222" r="12"/>
>     <line x1="430" y1="210" x2="430" y2="192"/>
>     <line x1="316" y1="262" x2="364" y2="262"/>
>     <polygon points="364,254 364,270 380,262"/>
>     <line x1="380" y1="262" x2="418" y2="262"/>
>     <circle cx="430" cy="262" r="12"/>
>     <line x1="430" y1="250" x2="430" y2="234"/>
>     <line x1="316" y1="300" x2="364" y2="300"/>
>     <polygon points="364,292 364,308 380,300"/>
>     <line x1="380" y1="300" x2="430" y2="300"/>
>     <line x1="430" y1="300" x2="430" y2="274"/>
>   </g>
>   <g fill="currentColor" font-family="sans-serif" font-size="10.5" text-anchor="middle">
>     <text x="40" y="45">X(Z)</text>
>     <text x="480" y="45">Y(Z)</text>
>     <text x="168" y="52">Z⁻¹</text>
>     <text x="168" y="94">Z⁻¹</text>
>     <text x="168" y="136">Z⁻¹</text>
>     <text x="124" y="56">0,1</text>
>     <text x="124" y="98">0,2</text>
>     <text x="124" y="140">0,3</text>
>     <text x="398" y="52">Z⁻¹</text>
>     <text x="398" y="94">Z⁻¹</text>
>     <text x="398" y="136">Z⁻¹</text>
>     <text x="352" y="56">0,75</text>
>     <text x="352" y="98">0,50</text>
>     <text x="352" y="140">0,25</text>
>     <text x="316" y="206">Z⁻¹</text>
>     <text x="316" y="246">Z⁻¹</text>
>     <text x="316" y="286">Z⁻¹</text>
>     <text x="372" y="210">0,01</text>
>     <text x="372" y="250">0,02</text>
>     <text x="372" y="288">0,03</text>
>     <text x="84" y="33" font-size="14">+</text>
>     <text x="84" y="73" font-size="14">+</text>
>     <text x="84" y="115" font-size="14">+</text>
>     <text x="240" y="33" font-size="14">+</text>
>     <text x="306" y="33" font-size="14">+</text>
>     <text x="306" y="73" font-size="14">+</text>
>     <text x="306" y="115" font-size="14">+</text>
>     <text x="430" y="185" font-size="14">+</text>
>     <text x="430" y="227" font-size="14">+</text>
>     <text x="430" y="267" font-size="14">+</text>
>   </g>
> </svg>

> **Answer #2: Hàm truyền đạt và xét Jury sơ đồ b (BT 2.31b)**
>
> Tách hệ thống thành hai khâu ghép nối tiếp $H(Z) = H_1(Z)\cdot H_2(Z)$:
>
> **1. Khâu trái $H_1(Z)$:**
>
> $$H_1(Z) = \frac{1}{1 - 0{,}1Z^{-1} - 0{,}2Z^{-2} - 0{,}3Z^{-3}}$$
>
> Xét Jury cho $D_1(Z) = Z^3 - 0{,}1Z^2 - 0{,}2Z - 0{,}3$ ($N = 3$ lẻ):
>
> - $D_1(1) = 0{,}4 > 0$ (thỏa); $D_1(-1) = -1{,}2 < 0$ (thỏa); $|a_3| = 0{,}3 < 1$ (thỏa).
> - Hàng 3: $[0{,}91,\; -0{,}16,\; -0{,}23]$ có $|c_0| = 0{,}91 > |c_2| = 0{,}23$ (thỏa).
> $\implies$ **$H_1(Z)$ ổn định**.
>
> **2. Khâu phải $H_2(Z)$:** gồm vòng thuận $H_{in}(Z) = \dfrac{1}{A(Z)}$ và nhánh phản hồi dương $H_{fb}(Z) = \dfrac{1}{B(Z)}$ với:
>
> $$A(Z) = 1 - 0{,}75Z^{-1} - 0{,}50Z^{-2} - 0{,}25Z^{-3}, \qquad B(Z) = 1 - 0{,}01Z^{-1} - 0{,}02Z^{-2} - 0{,}03Z^{-3}$$
>
> Suy ra:
>
> $$H_2(Z) = \frac{H_{in}(Z)}{1 - H_{in}(Z)H_{fb}(Z)} = \frac{B(Z)}{A(Z)B(Z) - 1}$$
>
> Khai triển mẫu số:
>
> $$A(Z)B(Z) - 1 = -0{,}76Z^{-1} - 0{,}5125Z^{-2} - 0{,}26Z^{-3} + 0{,}035Z^{-4} + 0{,}02Z^{-5} + 0{,}0075Z^{-6}$$
>
> Tách $-0{,}76Z^{-1}$ và chuẩn hóa đa thức mẫu bậc $N = 5$ (lẻ, $2N - 3 = 7$ hàng):
>
> $$D_2(Z) = Z^5 + 0{,}6743Z^4 + 0{,}3421Z^3 - 0{,}0461Z^2 - 0{,}0263Z - 0{,}0099$$
>
> - $D_2(1) = \dfrac{147}{76} \approx 1{,}9342 > 0$ (thỏa).
> - $D_2(-1) = -\dfrac{53}{76} \approx -0{,}6974 < 0$ (thỏa).
> - Bảng Jury (các hàng lẻ, làm tròn 4 chữ số thập phân):
>
> | Hàng | Các hệ số | Điều kiện |
> |---|---|---|
> | 1 ($a_i$) | $[1,\; 0{,}6743,\; 0{,}3421,\; -0{,}0461,\; -0{,}0263,\; -0{,}0099]$ | $1 > 0{,}0099$ (thỏa) |
> | 3 ($c_i$) | $[0{,}9999,\; 0{,}6741,\; 0{,}3417,\; -0{,}0427,\; -0{,}0197]$ | $0{,}9999 > 0{,}0197$ (thỏa) |
> | 5 ($d_i$) | $[0{,}9994,\; 0{,}6732,\; 0{,}3483,\; -0{,}0294]$ | $0{,}9994 > 0{,}0294$ (thỏa) |
> | 7 ($e_i$) | $[0{,}9980,\; 0{,}6830,\; 0{,}3679]$ | $0{,}9980 > 0{,}3679$ (thỏa) |
>
> $\implies$ Mọi điểm cực hữu hạn của $H_2(Z)$ đều nằm bên trong vòng tròn đơn vị.
>
> **Kết luận:** Hệ thống **ổn định theo tiêu chuẩn Jury** *(lưu ý thêm: do nhánh phản hồi ngoài không có trễ thuần nên mẫu chứa nhân tử $Z^{-1}$, xuất hiện số hạng dịch sớm $Z$ trên tử)*.
