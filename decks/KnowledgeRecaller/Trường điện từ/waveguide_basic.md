# Điện từ trường và truyền sóng

## Ống dẫn sóng (Waveguide)

### Điều kiện biên trong ống dẫn sóng chữ nhật

#### Đề bài

Xét ống dẫn sóng hình chữ nhật có kích thước mặt cắt ngang là $a \times b$, sóng truyền theo phương $z$. Thành ống được giả sử là vật dẫn điện lý tưởng (PEC – Perfect Electric Conductor).

> **Question #1: Điều kiện biên tại thành ống dẫn sóng PEC**
>
> Điều kiện biên là gì? Các thành phần điện trường và từ trường phải thỏa mãn điều kiện nào tại thành ống dẫn sóng PEC?

> **Answer #1: Điều kiện biên tại thành ống dẫn sóng PEC**
>
> Điều kiện biên (Boundary Conditions) là những quy luật mà điện trường và từ trường phải thỏa mãn tại mặt phân cách giữa hai môi trường.
>
> Đối với thành ống dẫn sóng PEC, có hai điều kiện quan trọng:
>
> - Thành phần điện trường tiếp tuyến với bề mặt bằng 0:
>
> $$
> \boxed{\vec E_t=0}
> $$
>
> - Thành phần từ trường pháp tuyến với bề mặt bằng 0:
>
> $$
> \boxed{\vec H_n=0}
> $$
>
> Trong đó:
> - $t$: thành phần tiếp tuyến với bề mặt thành ống.
> - $n$: thành phần pháp tuyến (vuông góc) với bề mặt thành ống.
>
> Đây là các điều kiện biên vật lý của vật dẫn điện lý tưởng, không phụ thuộc vào mode truyền sóng.

> **Question #2: Sự tồn tại của E và H tại biên**
>
> Điện trường và từ trường có tồn tại tại thành ống dẫn sóng PEC không? Những thành phần nào bằng 0 và những thành phần nào có thể khác 0?

> **Answer #2: Sự tồn tại của E và H tại biên**
>
> Có. Không được hiểu rằng toàn bộ điện trường và từ trường đều bằng 0 tại thành ống.
>
> Tại bề mặt PEC:
>
> | Thành phần | Điều kiện |
> |---|---|
> | $E_t$ | Bằng 0 |
> | $E_n$ | Có thể khác 0 |
> | $H_t$ | Có thể khác 0 |
> | $H_n$ | Bằng 0 |
>
> Giải thích:
> - $E_n$ có thể tồn tại do điện tích mặt trên thành dẫn.
> - $H_t$ có thể tồn tại do dòng điện mặt trên thành dẫn.
>
> Như vậy, điều kiện biên chỉ yêu cầu những thành phần trường nhất định bằng 0, chứ không yêu cầu toàn bộ $\vec E$ và $\vec H$ triệt tiêu tại biên.

### Phương trình sóng theo phương ngang

#### Đề bài

Xét ống dẫn sóng chữ nhật có kích thước $a \times b$, sóng truyền theo phương $z$. Giả sử điện trường và từ trường có dạng biến thiên theo phương truyền sóng là $e^{-j\beta z}$.

> **Question #1: Vai trò của điều kiện biên trong phương trình sóng**
>
> Điều kiện biên được sử dụng như thế nào để tìm phương trình và nghiệm sóng theo phương ngang của điện trường và từ trường?

> **Answer #1: Vai trò của điều kiện biên trong phương trình sóng**
>
> Từ phương trình Maxwell, ta suy ra phương trình Helmholtz cho điện trường và từ trường:
>
> $$
> \nabla^2\vec E+k^2\vec E=0
> $$
>
> $$
> \nabla^2\vec H+k^2\vec H=0
> $$
>
> Trong đó:
> - $k=\omega\sqrt{\mu\varepsilon}$ là số sóng trong môi trường.
> - $\beta$ là hằng số pha theo phương truyền sóng.
>
> Do sóng truyền theo phương $z$, giả sử:
>
> $$
> \vec E(x,y,z)=\vec E(x,y)e^{-j\beta z}
> $$
>
> $$
> \vec H(x,y,z)=\vec H(x,y)e^{-j\beta z}
> $$
>
> Khi đó:
>
> $$
> \nabla^2=\nabla_t^2+\frac{\partial^2}{\partial z^2}
> $$
>
> Với:
>
> $$
> \nabla_t^2=
> \frac{\partial^2}{\partial x^2}
> +\frac{\partial^2}{\partial y^2}
> $$
>
> Thay vào phương trình Helmholtz, ta thu được phương trình sóng theo mặt phẳng ngang:
>
> $$
> \boxed{
> \nabla_t^2\psi+k_c^2\psi=0
> }
> $$
>
> Trong đó:
>
> $$
> k_c^2=k^2-\beta^2
> $$
>
> $\psi$ là thành phần trường dọc được xét:
> - Với mode TM: $\psi=E_z$.
> - Với mode TE: $\psi=H_z$.
>
> **Vai trò của điều kiện biên:** Phương trình sóng xác định dạng nghiệm có thể tồn tại, còn điều kiện biên PEC giúp xác định những nghiệm nào thực sự phù hợp với ống dẫn sóng.

### Nghiệm phương trình sóng trong mode TE và TM

#### Đề bài

Xét ống dẫn sóng chữ nhật có kích thước $a \times b$, truyền sóng theo phương $z$. Phương trình sóng theo mặt phẳng ngang:

$$
\frac{\partial^2\psi}{\partial x^2}
+\frac{\partial^2\psi}{\partial y^2}
+k_c^2\psi=0
$$

Sử dụng phương pháp phân tách biến để tìm nghiệm tổng quát và áp dụng điều kiện biên PEC tại bốn thành ống $x=0,a$ và $y=0,b$ để xác định nghiệm riêng cho mode TE và TM.

> **Question #1: Nghiệm tổng quát của phương trình sóng ngang**
>
> Sử dụng phương pháp phân tách biến để tìm nghiệm tổng quát của phương trình sóng theo phương ngang.

> **Answer #1: Nghiệm tổng quát của phương trình sóng ngang**
>
> Giả sử nghiệm có dạng:
>
> $$
> \psi(x,y)=X(x)Y(y)
> $$
>
> Thay vào phương trình sóng:
>
> $$
> X''(x)Y(y)+X(x)Y''(y)
> +k_c^2X(x)Y(y)=0
> $$
>
> Chia hai vế cho $X(x)Y(y)$:
>
> $$
> \frac{X''(x)}{X(x)}
> +\frac{Y''(y)}{Y(y)}
> +k_c^2=0
> $$
>
> Vì mỗi biểu thức chỉ phụ thuộc vào một biến độc lập, ta đặt:
>
> $$
> \frac{X''(x)}{X(x)}=-k_x^2
> $$
>
> $$
> \frac{Y''(y)}{Y(y)}=-k_y^2
> $$
>
> Suy ra hai phương trình vi phân:
>
> $$
> X''(x)+k_x^2X(x)=0
> $$
>
> $$
> Y''(y)+k_y^2Y(y)=0
> $$
>
> Nghiệm tổng quát:
>
> $$
> X(x)=A\cos(k_xx)+B\sin(k_xx)
> $$
>
> $$
> Y(y)=C\cos(k_yy)+D\sin(k_yy)
> $$
>
> Kết hợp lại:
>
> $$
> \boxed{
> \psi(x,y)=
> (A\cos k_xx+B\sin k_xx)
> (C\cos k_yy+D\sin k_yy)
> }
> $$
>
> Đồng thời:
>
> $$
> \boxed{k_c^2=k_x^2+k_y^2}
> $$

> **Question #2: Nghiệm phương trình sóng của mode TM**
>
> Với mode TM ($H_z=0$, $E_z\neq0$), hãy áp dụng điều kiện biên PEC để tìm nghiệm của $E_z$.

> **Answer #2: Nghiệm phương trình sóng của mode TM**
>
> **Bước 1. Xác định điều kiện biên**
>
> Vì $E_z$ tiếp tuyến với cả bốn thành ống, điều kiện biên PEC yêu cầu:
>
> $$
> E_z(0,y)=E_z(a,y)=0
> $$
>
> $$
> E_z(x,0)=E_z(x,b)=0
> $$
>
> **Bước 2. Áp dụng điều kiện biên theo phương x**
>
> Từ nghiệm tổng quát:
>
> $$
> X(x)=A\cos(k_xx)+B\sin(k_xx)
> $$
>
> Tại $x=0$:
>
> $$
> X(0)=A=0
> $$
>
> Tại $x=a$:
>
> $$
> B\sin(k_xa)=0
> $$
>
> Để có nghiệm khác 0, $B\neq0$, do đó:
>
> $$
> \sin(k_xa)=0
> $$
>
> Suy ra:
>
> $$
> \boxed{k_x=\frac{m\pi}{a}}
> $$
>
> **Bước 3. Áp dụng điều kiện biên theo phương y**
>
> Tương tự:
>
> $$
> Y(y)=C\cos(k_yy)+D\sin(k_yy)
> $$
>
> Tại $y=0$:
>
> $$
> Y(0)=C=0
> $$
>
> Tại $y=b$:
>
> $$
> D\sin(k_yb)=0
> $$
>
> Để có nghiệm khác 0, $D\neq0$, do đó:
>
> $$
> \boxed{k_y=\frac{n\pi}{b}}
> $$
>
> **Bước 4. Kết hợp nghiệm**
>
> Thay các kết quả vào nghiệm tổng quát:
>
> $$
> X(x)=B\sin\left(\frac{m\pi x}{a}\right)
> $$
>
> $$
> Y(y)=D\sin\left(\frac{n\pi y}{b}\right)
> $$
>
> Gộp các hằng số và bổ sung sự biến thiên theo phương truyền sóng:
>
> $$
> \boxed{
> E_z(x,y,z)=E_{0mn}
> \sin\left(\frac{m\pi x}{a}\right)
> \sin\left(\frac{n\pi y}{b}\right)
> e^{-j\beta z}
> }
> $$
>
> Đây là nghiệm trường dọc của mode TM.
>
> Điều kiện chỉ số mode:
>
> $$
> \boxed{m,n=1,2,3,\ldots}
> $$
>
> Cả hai chỉ số đều phải khác 0 để trường $E_z$ không triệt tiêu hoàn toàn.

> **Question #3: Nghiệm phương trình sóng của mode TE**
>
> Với mode TE ($E_z=0$, $H_z\neq0$), hãy áp dụng điều kiện biên PEC để tìm nghiệm của $H_z$.

> **Answer #3: Nghiệm phương trình sóng của mode TE**
>
> **Bước 1. Xác định điều kiện biên**
>
> Với mode TE, $E_z=0$. Từ điều kiện điện trường tiếp tuyến bằng 0 tại thành ống và phương trình Maxwell, ta suy ra đạo hàm pháp tuyến của $H_z$ bằng 0:
>
> $$
> \boxed{\frac{\partial H_z}{\partial n}=0}
> $$
>
> Cụ thể tại bốn thành ống:
>
> $$
> \frac{\partial H_z}{\partial x}=0
> \quad \text{tại }x=0,a
> $$
>
> $$
> \frac{\partial H_z}{\partial y}=0
> \quad \text{tại }y=0,b
> $$
>
> **Bước 2. Áp dụng điều kiện biên theo phương x**
>
> Từ nghiệm tổng quát:
>
> $$
> X(x)=A\cos(k_xx)+B\sin(k_xx)
> $$
>
> Lấy đạo hàm:
>
> $$
> X'(x)=-Ak_x\sin(k_xx)+Bk_x\cos(k_xx)
> $$
>
> Tại $x=0$:
>
> $$
> X'(0)=Bk_x=0
> $$
>
> Với $k_x\neq0$, suy ra:
>
> $$
> B=0
> $$
>
> Tại $x=a$:
>
> $$
> X'(a)=-Ak_x\sin(k_xa)=0
> $$
>
> Để có nghiệm khác 0:
>
> $$
> \sin(k_xa)=0
> $$
>
> Suy ra:
>
> $$
> \boxed{k_x=\frac{m\pi}{a}}
> $$
>
> **Bước 3. Áp dụng điều kiện biên theo phương y**
>
> Tương tự, ta có:
>
> $$
> Y'(y)=-Ck_y\sin(k_yy)+Dk_y\cos(k_yy)
> $$
>
> Tại $y=0$:
>
> $$
> Y'(0)=Dk_y=0
> $$
>
> Suy ra $D=0$.
>
> Tại $y=b$:
>
> $$
> Y'(b)=-Ck_y\sin(k_yb)=0
> $$
>
> Để có nghiệm khác 0:
>
> $$
> \boxed{k_y=\frac{n\pi}{b}}
> $$
>
> **Bước 4. Kết hợp nghiệm**
>
> Thay các kết quả vào nghiệm tổng quát:
>
> $$
> X(x)=A\cos\left(\frac{m\pi x}{a}\right)
> $$
>
> $$
> Y(y)=C\cos\left(\frac{n\pi y}{b}\right)
> $$
>
> Gộp các hằng số và bổ sung sự biến thiên theo phương truyền sóng:
>
> $$
> \boxed{
> H_z(x,y,z)=H_{0mn}
> \cos\left(\frac{m\pi x}{a}\right)
> \cos\left(\frac{n\pi y}{b}\right)
> e^{-j\beta z}
> }
> $$
>
> Đây là nghiệm trường dọc của mode TE.
>
> Điều kiện chỉ số mode:
>
> $$
> \boxed{
> m,n=0,1,2,\ldots
> }
> $$
>
> Tuy nhiên, $m,n$ không được đồng thời bằng 0 vì khi đó $k_c=0$ và không tạo thành một mode TE truyền được trong ống dẫn sóng chữ nhật rỗng.

### Ý nghĩa chỉ số mode và tần số cắt

#### Đề bài

Xét nghiệm trường dọc của hai mode:

Mode TM:

$$
E_z=E_{0mn}
\sin\left(\frac{m\pi x}{a}\right)
\sin\left(\frac{n\pi y}{b}\right)e^{-j\beta z}
$$

Mode TE:

$$
H_z=H_{0mn}
\cos\left(\frac{m\pi x}{a}\right)
\cos\left(\frac{n\pi y}{b}\right)e^{-j\beta z}
$$

> **Question #1: Ý nghĩa của các chỉ số m và n**
>
> Các chỉ số mode $m,n$ biểu thị điều gì trong ống dẫn sóng chữ nhật?

> **Answer #1: Ý nghĩa của các chỉ số m và n**
>
> $m,n$ là các chỉ số mode (Mode Indices), biểu thị bậc biến thiên của trường điện từ theo hai phương ngang:
>
> - $m$: xác định sự biến thiên của trường theo phương $x$, tương ứng với chiều rộng $a$.
> - $n$: xác định sự biến thiên của trường theo phương $y$, tương ứng với chiều cao $b$.
>
> Hai chỉ số này quyết định số nửa chu kỳ biến thiên của phân bố trường trên hai phương ngang.
>
> Các số sóng theo phương ngang được xác định bởi:
>
> $$
> \boxed{k_x=\frac{m\pi}{a}}
> $$
>
> $$
> \boxed{k_y=\frac{n\pi}{b}}
> $$
>
> Ví dụ:
>
> - TE$_{10}$: trường không biến thiên theo $y$, có một nửa chu kỳ biến thiên theo $x$.
> - TE$_{20}$: trường không biến thiên theo $y$, có hai nửa chu kỳ biến thiên theo $x$.
> - TE$_{01}$: trường không biến thiên theo $x$, có một nửa chu kỳ biến thiên theo $y$.
>
> Đối với mode TM, các chỉ số $m,n$ phải lớn hơn hoặc bằng 1. Đối với mode TE, một trong hai chỉ số có thể bằng 0 nhưng không được đồng thời bằng 0.

> **Question #2: Mối liên hệ giữa chỉ số mode và tần số cắt**
>
> Các chỉ số mode $m,n$ ảnh hưởng như thế nào đến số sóng cắt và tần số cắt của ống dẫn sóng?

> **Answer #2: Mối liên hệ giữa chỉ số mode và tần số cắt**
>
> Từ hai số sóng theo phương ngang:
>
> $$
> k_x=\frac{m\pi}{a},\qquad
> k_y=\frac{n\pi}{b}
> $$
>
> Ta có:
>
> $$
> k_c^2=k_x^2+k_y^2
> $$
>
> Suy ra:
>
> $$
> \boxed{
> k_c=
> \sqrt{
> \left(\frac{m\pi}{a}\right)^2+
> \left(\frac{n\pi}{b}\right)^2
> }
> }
> $$
>
> Hằng số pha theo phương truyền sóng:
>
> $$
> \boxed{\beta=\sqrt{k^2-k_c^2}}
> $$
>
> Với:
>
> $$
> k=\omega\sqrt{\mu\varepsilon}
> $$
>
> Tại tần số cắt, $\beta=0$, do đó:
>
> $$
> \omega_c\sqrt{\mu\varepsilon}=k_c
> $$
>
> Suy ra tần số cắt:
>
> $$
> \boxed{
> f_c=
> \frac{1}{2\sqrt{\mu\varepsilon}}
> \sqrt{
> \left(\frac{m}{a}\right)^2+
> \left(\frac{n}{b}\right)^2
> }
> }
> $$
>
> Trong môi trường không khí hoặc chân không, có thể sử dụng gần đúng:
>
> $$
> \boxed{
> f_c=
> \frac{c}{2}
> \sqrt{
> \left(\frac{m}{a}\right)^2+
> \left(\frac{n}{b}\right)^2
> }
> }
> $$
>
> Trong đó $c$ là tốc độ ánh sáng trong chân không.
>
> Ý nghĩa:
>
> - Khi $f<f_c$: $\beta$ là số ảo, sóng suy giảm theo phương $z$, không truyền công suất trung bình theo phương này.
> - Khi $f=f_c$: $\beta=0$, sóng ở trạng thái cắt.
> - Khi $f>f_c$: $\beta$ là số thực, mode có thể truyền sóng.
>
> Mỗi cặp chỉ số $(m,n)$ tương ứng với một mode có tần số cắt riêng.

> **Question #3: Mode cơ bản của ống dẫn sóng chữ nhật**
>
> Mode cơ bản (Dominant Mode) của ống dẫn sóng chữ nhật là gì? Với điều kiện nào mode TE$_{10}$ là mode cơ bản?

> **Answer #3: Mode cơ bản của ống dẫn sóng chữ nhật**
>
> Mode cơ bản là mode có tần số cắt thấp nhất trong các mode có thể tồn tại.
>
> Với ống dẫn sóng chữ nhật có $a>b$, mode TE$_{10}$ thường là mode cơ bản.
>
> Tần số cắt của TE$_{10}$:
>
> $$
> \boxed{f_{c,10}=\frac{c}{2a}}
> $$
>
> Mode TE$_{10}$ có:
>
> - $m=1$: một nửa chu kỳ biến thiên theo chiều rộng $a$.
> - $n=0$: không biến thiên theo chiều cao $b$.
>
> Do $a>b$, tần số cắt của TE$_{10}$ thấp hơn các mode TE$_{01}$ và TM$_{11}$.
>
> Vì vậy, khi vận hành ống dẫn sóng trong dải tần thích hợp, TE$_{10}$ thường là mode duy nhất truyền được.
