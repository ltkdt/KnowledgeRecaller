# Điện từ trường

## Phép toán vi phân trong các hệ tọa độ

### 1. Hệ số tỷ lệ và phần tử độ dài

#### Đề bài

> **Question #1: Hệ số tỷ lệ trong hệ tọa độ trực giao**
>
> Hệ số tỷ lệ là gì? Làm thế nào xác định hệ số tỷ lệ từ phần tử độ dài?

> **Answer #1: Xác định hệ số tỷ lệ**
>
> Trong hệ tọa độ trực giao $(u_1,u_2,u_3)$, phần tử độ dài:
>
> $$d\vec l=h_1du_1\hat u_1+h_2du_2\hat u_2+h_3du_3\hat u_3$$
>
> Trong đó $h_1,h_2,h_3$ là các hệ số tỷ lệ (scale factors).
>
> Hệ số $h_i$ cho biết khoảng cách thực tế thay đổi bao nhiêu khi tọa độ $u_i$ thay đổi một lượng $du_i$.
>
> Bảng hệ số tỷ lệ:
>
> | Hệ tọa độ | Tọa độ | $h_1$ | $h_2$ | $h_3$ |
> |---|---|---|---|---|
> | Đề-các | $(x,y,z)$ | $1$ | $1$ | $1$ |
> | Trụ | $(\rho,\phi,z)$ | $1$ | $\rho$ | $1$ |
> | Cầu | $(r,\theta,\phi)$ | $1$ | $r$ | $r\sin\theta$ |
>
> Phần tử độ dài tương ứng:
>
> - Đề-các: $d\vec l=dx\hat x+dy\hat y+dz\hat z$.
> - Trụ: $d\vec l=d\rho\hat\rho+\rho d\phi\hat\phi+dz\hat z$.
> - Cầu: $d\vec l=dr\hat r+r d\theta\hat\theta+r\sin\theta d\phi\hat\phi$.


> **Question #2: Hệ số tỷ lệ trong hệ tọa độ trực giao**
>
> Hệ số tỷ lệ là gì? Làm thế nào xác định hệ số tỷ lệ từ phần tử độ dài?

> **Answer #2: Xác định hệ số tỷ lệ**
>
> Trong hệ tọa độ trực giao \((u_1,u_2,u_3)\):
>
> $$d\vec l=h_1du_1\hat u_1+h_2du_2\hat u_2+h_3du_3\hat u_3$$
>
> Trong đó \(h_1,h_2,h_3\) là các hệ số tỷ lệ (scale factors).
>
> Hệ số \(h_i\) cho biết khoảng cách thực tế thay đổi bao nhiêu khi tọa độ \(u_i\) thay đổi một lượng \(du_i\).
>
> | Hệ tọa độ | Tọa độ | \(h_1\) | \(h_2\) | \(h_3\) |
> |---|---|---|---|---|
> | Đề-các | \((x,y,z)\) | \(1\) | \(1\) | \(1\) |
> | Trụ | \((\rho,\phi,z)\) | \(1\) | \(\rho\) | \(1\) |
> | Cầu | \((r,\theta,\phi)\) | \(1\) | \(r\) | \(r\sin\theta\) |
>
> Phần tử độ dài:
>
> - Đề-các: \(d\vec l=dx\hat x+dy\hat y+dz\hat z\).
> - Trụ: \(d\vec l=d\rho\hat\rho+\rho d\phi\hat\phi+dz\hat z\).
> - Cầu: \(d\vec l=dr\hat r+r d\theta\hat\theta+r\sin\theta d\phi\hat\phi\).

> **Question #3: Quan hệ giữa gradient và hệ số tỷ lệ**
>
> Vì sao khi đạo hàm theo một tọa độ lại xuất hiện hệ số nghịch đảo của hệ số tỷ lệ tương ứng?

> **Answer #3: Gradient và nghịch đảo hệ số tỷ lệ**
>
> Theo định nghĩa:
>
> $$dV=\nabla V\cdot d\vec l$$
>
> Thay phần tử độ dài:
>
> $$dV=\sum_i(\nabla V)_ih_i du_i$$
>
> Mặt khác, vi phân toàn phần:
>
> $$dV=\sum_i\frac{\partial V}{\partial u_i}du_i$$
>
> So sánh hai biểu thức:
>
> $$\boxed{(\nabla V)_i=\frac{1}{h_i}\frac{\partial V}{\partial u_i}}$$
>
> Quy tắc: Thành phần gradient theo hướng nào thì đạo hàm theo tọa độ hướng đó và chia cho hệ số tỷ lệ tương ứng.
>
> Ví dụ trong hệ tọa độ trụ:
>
> $$dl_\phi=\rho d\phi\Rightarrow h_\phi=\rho$$
>
> Do đó:
>
> $$\boxed{(\nabla V)_\phi=\frac{1}{\rho}\frac{\partial V}{\partial\phi}}$$


> **Question #4: Công thức tổng quát của gradient, divergence và curl**
>
> Cho hệ tọa độ trực giao \((u_1,u_2,u_3)\), có các hệ số tỷ lệ \(h_1,h_2,h_3\) và vector:
>
> $$\vec A=A_1\hat u_1+A_2\hat u_2+A_3\hat u_3$$
>
> Viết công thức tổng quát của gradient, divergence và curl.

> **Answer #4: Công thức tổng quát**
>
> **1. Gradient**
>
> Với hàm vô hướng \(V\):
>
> $$\boxed{\nabla V=\sum_{i=1}^{3}\frac{1}{h_i}\frac{\partial V}{\partial u_i}\hat u_i}$$
>
> **2. Divergence**
>
> $$\boxed{\nabla\cdot\vec A=\frac{1}{h_1h_2h_3}\left[\frac{\partial(h_2h_3A_1)}{\partial u_1}+\frac{\partial(h_3h_1A_2)}{\partial u_2}+\frac{\partial(h_1h_2A_3)}{\partial u_3}\right]}$$
>
> **3. Curl**
>
> $$\boxed{\nabla\times\vec A=\frac{1}{h_1h_2h_3}\begin{vmatrix}h_1\hat u_1&h_2\hat u_2&h_3\hat u_3\\\frac{\partial}{\partial u_1}&\frac{\partial}{\partial u_2}&\frac{\partial}{\partial u_3}\\h_1A_1&h_2A_2&h_3A_3\end{vmatrix}}$$
>
> **Ý nghĩa các công thức:**
>
> - Gradient: Mỗi thành phần đạo hàm được chia cho hệ số tỷ lệ tương ứng.
> - Divergence: Có các tích hệ số tỷ lệ trong từng thành phần và hệ số chuẩn hóa \(1/(h_1h_2h_3)\).
> - Curl: Có các hệ số tỷ lệ ở cả tử và mẫu của định thức.
>
> **Lưu ý:** Không thể chỉ lấy nghịch đảo hệ số tỷ lệ rồi gắn vào mọi phép đạo hàm. Quy tắc đó áp dụng trực tiếp cho gradient; divergence và curl phải sử dụng công thức tổng quát vì còn phụ thuộc vào hình học của hệ tọa độ.

#### Đề bài

> **Question #2: Quan hệ giữa gradient và hệ số tỷ lệ**
>
> Vì sao khi đạo hàm theo một tọa độ lại xuất hiện hệ số nghịch đảo của hệ số tỷ lệ tương ứng?

> **Answer #2: Gradient và nghịch đảo hệ số tỷ lệ**
>
> Theo định nghĩa:
>
> $$dV=\nabla V\cdot d\vec l$$
>
> Thay phần tử độ dài:
>
> $$dV=\sum_i(\nabla V)_ih_i du_i$$
>
> Mặt khác, vi phân toàn phần:
>
> $$dV=\sum_i\frac{\partial V}{\partial u_i}du_i$$
>
> So sánh hai biểu thức:
>
> $$\boxed{(\nabla V)_i=\frac{1}{h_i}\frac{\partial V}{\partial u_i}}$$
>
> Quy tắc: Thành phần gradient theo hướng nào thì đạo hàm theo tọa độ hướng đó và chia cho hệ số tỷ lệ tương ứng.
>
> Ví dụ trong hệ tọa độ trụ:
>
> $$d l_\phi=\rho d\phi\Rightarrow h_\phi=\rho$$
>
> Do đó:
>
> $$\boxed{(\nabla V)_\phi=\frac{1}{\rho}\frac{\partial V}{\partial\phi}}$$
>
> Hệ số $1/\rho$ chuyển mức biến thiên theo góc thành mức biến thiên theo khoảng cách thực tế.

### 2. Các toán tử vi phân

#### Đề bài

> **Question #1: Công thức gradient trong ba hệ tọa độ**
>
> Viết công thức gradient của hàm vô hướng $V$ trong hệ Đề-các, trụ và cầu.

> **Answer #1: Gradient**
>
> **Hệ Đề-các:**
>
> $$\boxed{\nabla V=\hat x\frac{\partial V}{\partial x}+\hat y\frac{\partial V}{\partial y}+\hat z\frac{\partial V}{\partial z}}$$
>
> **Hệ trụ:**
>
> $$\boxed{\nabla V=\hat\rho\frac{\partial V}{\partial\rho}+\hat\phi\frac{1}{\rho}\frac{\partial V}{\partial\phi}+\hat z\frac{\partial V}{\partial z}}$$
>
> **Hệ cầu:**
>
> $$\boxed{\nabla V=\hat r\frac{\partial V}{\partial r}+\hat\theta\frac{1}{r}\frac{\partial V}{\partial\theta}+\hat\phi\frac{1}{r\sin\theta}\frac{\partial V}{\partial\phi}}$$

#### Đề bài

> **Question #2: Công thức divergence trong ba hệ tọa độ**
>
> Viết công thức divergence của vector $\vec A$ trong hệ Đề-các, trụ và cầu.

> **Answer #2: Divergence**
>
> **Hệ Đề-các:**
>
> $$\boxed{\nabla\cdot\vec A=\frac{\partial A_x}{\partial x}+\frac{\partial A_y}{\partial y}+\frac{\partial A_z}{\partial z}}$$
>
> **Hệ trụ:**
>
> $$\boxed{\nabla\cdot\vec A=\frac{1}{\rho}\frac{\partial(\rho A_\rho)}{\partial\rho}+\frac{1}{\rho}\frac{\partial A_\phi}{\partial\phi}+\frac{\partial A_z}{\partial z}}$$
>
> **Hệ cầu:**
>
> $$\boxed{\nabla\cdot\vec A=\frac{1}{r^2}\frac{\partial(r^2A_r)}{\partial r}+\frac{1}{r\sin\theta}\frac{\partial(A_\theta\sin\theta)}{\partial\theta}+\frac{1}{r\sin\theta}\frac{\partial A_\phi}{\partial\phi}}$$

#### Đề bài

> **Question #3: Công thức curl trong ba hệ tọa độ**
>
> Viết công thức curl của vector $\vec A$ trong hệ Đề-các, trụ và cầu.

> **Answer #3: Curl**
>
> **Hệ Đề-các:**
>
> $$\nabla\times\vec A=\begin{vmatrix}\hat x&\hat y&\hat z\\\frac{\partial}{\partial x}&\frac{\partial}{\partial y}&\frac{\partial}{\partial z}\\A_x&A_y&A_z\end{vmatrix}$$
>
> **Hệ trụ:**
>
> $$\boxed{\begin{aligned}
> \nabla\times\vec A={}&\hat\rho\left(\frac{1}{\rho}\frac{\partial A_z}{\partial\phi}-\frac{\partial A_\phi}{\partial z}\right)\\
> &+\hat\phi\left(\frac{\partial A_\rho}{\partial z}-\frac{\partial A_z}{\partial\rho}\right)\\
> &+\hat z\frac{1}{\rho}\left[\frac{\partial(\rho A_\phi)}{\partial\rho}-\frac{\partial A_\rho}{\partial\phi}\right]
> \end{aligned}}$$
>
> **Hệ cầu:**
>
> $$\boxed{\begin{aligned}
> \nabla\times\vec A={}&\hat r\frac{1}{r\sin\theta}\left[\frac{\partial(A_\phi\sin\theta)}{\partial\theta}-\frac{\partial A_\theta}{\partial\phi}\right]\\
> &+\hat\theta\frac{1}{r}\left[\frac{1}{\sin\theta}\frac{\partial A_r}{\partial\phi}-\frac{\partial(rA_\phi)}{\partial r}\right]\\
> &+\hat\phi\frac{1}{r}\left[\frac{\partial(rA_\theta)}{\partial r}-\frac{\partial A_r}{\partial\theta}\right]
> \end{aligned}}$$

### 3. Quy tắc áp dụng và rút gọn phép tính

#### Đề bài

> **Question #1: Cách tự xây dựng và áp dụng công thức**
>
> Khi chuyển từ hệ tọa độ Đề-các sang hệ trụ hoặc cầu, cần thực hiện những bước nào để tính grad, div và curl?

> **Answer #1: Quy trình tính toán**
>
> 1. Xác định hệ tọa độ đang sử dụng.
> 2. Viết phần tử độ dài để xác định các hệ số tỷ lệ $h_i$.
> 3. Biểu diễn vector theo các vector đơn vị của hệ tọa độ mới.
> 4. Xác định thành phần vector nào bằng 0.
> 5. Kiểm tra sự phụ thuộc của trường vào từng tọa độ.
> 6. Sử dụng công thức grad, div hoặc curl tương ứng.
> 7. Loại bỏ các số hạng có đạo hàm bằng 0 hoặc thành phần vector bằng 0.
>
> Lưu ý:
>
> - Với gradient, mỗi thành phần có hệ số nghịch đảo $1/h_i$.
> - Với divergence và curl, không chỉ lấy nghịch đảo hệ số tỷ lệ mà phải sử dụng công thức tổng quát vì còn có các hệ số hình học.
> - Các vector đơn vị trong hệ trụ và cầu có thể thay đổi theo vị trí, do đó không thể áp dụng trực tiếp cách khai triển định thức của hệ Đề-các.

#### Đề bài

> **Question #2: Rút gọn curl khi trường không phụ thuộc góc phương vị**
>
> Trong hệ tọa độ cầu, nếu $A_\phi=0$ và trường không phụ thuộc vào $\phi$, công thức curl được rút gọn như thế nào?

> **Answer #2: Rút gọn curl trong hệ cầu**
>
> Công thức tổng quát:
>
> $$\nabla\times\vec A=\hat r(\nabla\times\vec A)_r+\hat\theta(\nabla\times\vec A)_\theta+\hat\phi(\nabla\times\vec A)_\phi$$
>
> Với $A_\phi=0$ và $\partial/\partial\phi=0$:
>
> $$ (\nabla\times\vec A)_r=0 $$
>
> $$ (\nabla\times\vec A)_\theta=0 $$
>
> Chỉ còn:
>
> $$\boxed{(\nabla\times\vec A)_\phi=\frac{1}{r}\left[\frac{\partial(rA_\theta)}{\partial r}-\frac{\partial A_r}{\partial\theta}\right]}$$
>
> Đây là trường hợp được sử dụng khi tính từ trường của lưỡng cực Hertz có vector thế từ nằm trong mặt phẳng kinh tuyến.

### 4. Chuyển đổi vector đơn vị giữa các hệ tọa độ

#### Đề bài

> **Question #1: Chuyển đổi vector đơn vị từ Đề-các sang hệ cầu**
>
> Viết các vector đơn vị $\hat r$, $\hat\theta$, $\hat\phi$ theo $\hat x$, $\hat y$, $\hat z$ và biểu diễn $\hat z$ theo $\hat r$, $\hat\theta$.

> **Answer #1: Chuyển đổi vector đơn vị**
>
> $$\boxed{\begin{aligned}
> \hat r={}&\hat x\sin\theta\cos\phi+\hat y\sin\theta\sin\phi+\hat z\cos\theta\\
> \hat\theta={}&\hat x\cos\theta\cos\phi+\hat y\cos\theta\sin\phi-\hat z\sin\theta\\
> \hat\phi={}&-\hat x\sin\phi+\hat y\cos\phi
> \end{aligned}}$$
>
> Đặc biệt:
>
> $$\boxed{\hat z=\hat r\cos\theta-\hat\theta\sin\theta}$$
>
> Công thức này hữu ích khi vector ban đầu được cho theo trục $z$ nhưng cần tính grad, div hoặc curl trong hệ tọa độ cầu.

#### Đề bài

> **Question #2: Chuyển đổi vector đơn vị từ Đề-các sang hệ trụ**
>
> Viết các vector đơn vị $\hat\rho$, $\hat\phi$ theo $\hat x$, $\hat y$.

> **Answer #2: Chuyển đổi vector đơn vị**
>
> $$\boxed{\begin{aligned}
> \hat\rho&=\hat x\cos\phi+\hat y\sin\phi\\
> \hat\phi&=-\hat x\sin\phi+\hat y\cos\phi\\
> \hat z&=\hat z
> \end{aligned}}$$
>
> Các vector đơn vị này phụ thuộc vào góc $\phi$, do đó thay đổi theo vị trí trong mặt phẳng $xy$.
