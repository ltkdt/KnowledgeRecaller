# Truyền thông số (Digital Communications)

## Chương 6: Truyền dẫn băng gốc và mã hóa đường truyền

### Bài 6.1: Tách sóng điểm giữa và tối ưu hóa thành phần một chiều (DC)

#### Đề bài

Một tín hiệu xung chữ nhật băng gốc NRZ được dùng để truyền dữ liệu qua một tuyến liên kết đơn chặng. Các mức điện áp nhị phân biểu diễn cho bit $0$ và bit $1$ lần lượt là $-2.5\text{ V}$ và $+3.5\text{ V}$. Máy thu sử dụng quá trình quyết định điểm giữa.
1. Tính xác suất lỗi ký hiệu ($P_e$) khi có nhiễu Gauss với biên độ hiệu dụng (RMS) là $705\text{ mV}$.
2. Công suất máy phát có thể giảm đi bao nhiêu (tính bằng dB) nếu thành phần một chiều (DC) được giảm xuống giá trị tối ưu?

> **Question #1: Tính xác suất lỗi ký hiệu ($P_e$) trong nhiễu Gauss**
>
> Xác định xác suất lỗi ký hiệu ($P_e$) tại đầu thu cho tín hiệu nhị phân NRZ có các mức điện áp $V_0 = -2.5\text{ V}$, $V_1 = +3.5\text{ V}$ và nhiễu Gauss có giá trị hiệu dụng $\sigma = 705\text{ mV}$.

> **Answer #1: Tính xác suất lỗi ký hiệu ($P_e$) trong nhiễu Gauss**
>
> - **Công thức xác suất lỗi ký hiệu nhị phân trong nhiễu Gauss (Mục 6.2.1, PT 6.8):**
>   $$P_e = \frac{1}{2}\left[1 - \text{erf}\left(\frac{\Delta V}{2\sigma\sqrt{2}}\right)\right]$$
> - **Tính toán từng bước:**
>   - Khoảng cách điện áp giữa hai mức ký hiệu:
>     $$\Delta V = V_1 - V_0 = 3.5 - (-2.5) = 6.0\text{ V}$$
>   - Biên độ nhiễu hiệu dụng: $\sigma = 705\text{ mV} = 0.705\text{ V}$.
>   - Đối số của hàm sai số $\text{erf}(z)$:
>     $$z = \frac{\Delta V}{2\sigma\sqrt{2}} = \frac{6.0}{2 \times 0.705 \times \sqrt{2}} \approx 3.009$$
>   - Tra bảng hàm sai số với $z = 3.009 \implies \text{erf}(3.009) \approx 0.9999792$.
> - **Kết quả:**
>   $$P_e = \frac{1}{2}(1 - 0.9999792) \approx 1.04 \times 10^{-5}$$

> **Question #2: Tính mức công suất phát tiết kiệm được khi tối ưu thành phần DC**
>
> Công suất máy phát có thể giảm đi bao nhiêu dB nếu dịch hai mức điện áp $(-2.5\text{ V}, +3.5\text{ V})$ về giá trị tối ưu thành phần DC mà vẫn giữ nguyên khoảng cách điện áp $\Delta V = 6.0\text{ V}$?

> **Answer #2: Tính mức công suất phát tiết kiệm được khi tối ưu thành phần DC**
>
> - **Nguyên lý tối ưu thành phần DC (Mục 6.4.2):**
>   - Với các bit $0$ và $1$ đồng xác suất ($p = 0.5$), thành phần một chiều được triệt tiêu hoàn toàn ($V_{\text{DC}} = 0\text{ V}$) khi sử dụng tín hiệu đối cực (polar) đối xứng quanh $0\text{ V}$, tức là mức điện áp mới là $\pm \frac{\Delta V}{2} = (-3.0\text{ V}, +3.0\text{ V})$.
> - **So sánh công suất trung bình chuẩn hóa (trên tải $1\,\Omega$):**
>   - Trước khi tối ưu DC (mức $-2.5\text{ V}$ và $+3.5\text{ V}$):
>     $$S_1 = \frac{1}{2}(-2.5)^2 + \frac{1}{2}(+3.5)^2 = \frac{6.25 + 12.25}{2} = 9.25\text{ W}$$
>   - Sau khi tối ưu DC (mức $-3.0\text{ V}$ và $+3.0\text{ V}$):
>     $$S_2 = \frac{1}{2}(-3.0)^2 + \frac{1}{2}(+3.0)^2 = 9.00\text{ W}$$
> - **Mức giảm công suất phát (dB):**
>   $$\Delta P_{\text{dB}} = 10\log_{10}\left(\frac{S_1}{S_2}\right) = 10\log_{10}\left(\frac{9.25}{9.00}\right) \approx 0.119\text{ dB} \approx 0.12\text{ dB}$$

---

### Bài 6.2: Tính công suất phát trung bình và công suất phát đỉnh cho tín hiệu Unipolar RZ

#### Đề bài

Tìm công suất phát trung bình và công suất phát đỉnh yêu cầu cho một tuyến liên kết đơn chặng dài $2\text{ km}$ sử dụng tín hiệu xung chữ nhật đơn cực RZ (tỷ lệ xung/khoảng trống 50% – *50% mark space ratio*) và tách sóng điểm giữa, sao cho xác suất lỗi bit không vượt quá $10^{-6}$. Suy hao riêng của đường truyền (đã được cân bằng hoàn hảo) là $1.8\text{ dB/km}$ và công suất nhiễu (Gauss) tại đầu vào mạch quyết định máy thu là $1.8\text{ mW}$. (Giả sử mức trở kháng thuần ở đầu ra máy phát và đầu vào mạch quyết định đều bằng trở kháng đặc tính của đường truyền).

> **Question #1: Tìm tỷ số điện áp trên nhiễu $(\Delta V / \sigma)$ yêu cầu tại đầu vào máy thu**
>
> Với xác suất lỗi bit yêu cầu $P_b = P_e = 10^{-6}$ trong nhiễu Gauss, tỷ số $\frac{\Delta V}{\sigma}$ tại thời điểm lấy mẫu của mạch quyết định phải bằng bao nhiêu?

> **Answer #1: Tìm tỷ số điện áp trên nhiễu $(\Delta V / \sigma)$ yêu cầu tại đầu vào máy thu**
>
> - **Áp dụng công thức xác suất lỗi bit cho tín hiệu nhị phân đồng xác suất:**
>   $$P_e = \frac{1}{2}\left[1 - \text{erf}\left(\frac{\Delta V}{2\sigma\sqrt{2}}\right)\right] = 10^{-6}$$
>   $$\implies \text{erf}\left(\frac{\Delta V}{2\sigma\sqrt{2}}\right) = 1 - 2 \times 10^{-6} = 0.999998$$
> - **Tra bảng hàm sai số ngược ($\text{erf}^{-1}$):**
>   $$\frac{\Delta V}{2\sigma\sqrt{2}} \approx 3.3612 \implies \frac{\Delta V}{\sigma} = 3.3612 \times 2\sqrt{2} \approx 9.5069$$

> **Question #2: Tính công suất đỉnh và công suất trung bình tại đầu vào mạch thu**
>
> Biết công suất nhiễu tại đầu thu là $N = 1.8\text{ mW}$ và tín hiệu sử dụng mã đơn cực RZ (tỷ lệ xung/khoảng trống 50%), hãy tính công suất đỉnh ($S_{R,\text{peak}}$) và công suất trung bình ($S_{R,\text{mean}}$) tại đầu thu.

> **Answer #2: Tính công suất đỉnh và công suất trung bình tại đầu vào mạch thu**
>
> - **Công suất đỉnh tại đầu thu ($S_{R,\text{peak}}$):**
>   - Gọi $R$ là trở kháng đặc tính đường truyền, ta có công suất nhiễu $N = \frac{\sigma^2}{R} = 1.8\text{ mW}$.
>   - Khi phát xung mức đỉnh $\Delta V$:
>     $$S_{R,\text{peak}} = \frac{(\Delta V)^2}{R} = \left(\frac{\Delta V}{\sigma}\right)^2 \cdot N = (9.5069)^2 \times 1.8\text{ mW} \approx 162.69\text{ mW}$$
> - **Công suất trung bình tại đầu thu ($S_{R,\text{mean}}$):**
>   - Với mã đơn cực RZ (50% duty cycle): bit $1$ xuất hiện với xác suất $0.5$ và xung chỉ chiếm $50\%$ chu kỳ bit ($\tau = 0.5\,T_o$), bit $0$ có điện áp bằng $0\text{ V}$.
>   - Do đó công suất trung bình bằng $\frac{1}{2} \times \frac{1}{2} = \frac{1}{4}$ công suất đỉnh:
>     $$S_{R,\text{mean}} = \frac{1}{4} S_{R,\text{peak}} = \frac{162.69}{4} \approx 40.67\text{ mW}$$

> **Question #3: Tính công suất phát trung bình và công suất phát đỉnh tại đầu ra máy phát**
>
> Với đường truyền dài $2\text{ km}$ và suy hao riêng $1.8\text{ dB/km}$, hãy tính công suất phát trung bình ($P_{T,\text{mean}}$) và công suất phát đỉnh ($P_{T,\text{peak}}$) yêu cầu ở đầu phát.

> **Answer #3: Tính công suất phát trung bình và công suất phát đỉnh tại đầu ra máy phát**
>
> - **Tổng suy hao đường truyền:**
>   $$L_{\text{dB}} = 2\text{ km} \times 1.8\text{ dB/km} = 3.6\text{ dB}$$
>   - Hệ số suy hao công suất tuyến tính:
>     $$L = 10^{\frac{3.6}{10}} = 10^{0.36} \approx 2.2909$$
> - **Công suất phát trung bình ($P_{T,\text{mean}}$):**
>   $$P_{T,\text{mean}} = S_{R,\text{mean}} \times L = 40.67\text{ mW} \times 2.2909 \approx 93.17\text{ mW} \approx 93\text{ mW}$$
> - **Công suất phát đỉnh ($P_{T,\text{peak}}$):**
>   $$P_{T,\text{peak}} = S_{R,\text{peak}} \times L = 162.69\text{ mW} \times 2.2909 \approx 372.7\text{ mW} \approx 0.37\text{ W}$$