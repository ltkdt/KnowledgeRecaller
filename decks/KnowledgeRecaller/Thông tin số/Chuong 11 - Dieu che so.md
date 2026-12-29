# Thông tin số

## Chương 11: Điều chế sóng mang băng thông (Bandpass Modulation of a Carrier Signal)

### Bài 11.1: Tốc độ bit tối đa của hệ thống điều chế khóa đóng-ngắt (OOK)

#### Đề bài

Một tín hiệu xung vuông điều chế khóa đóng-ngắt (OOK) có công suất sóng mang trung bình tại đầu vào của một bộ thu tương quan lý tưởng là $8.0\text{ nW}$. Mật độ phổ công suất tạp âm một phía đo tại cùng điểm đó là $2.0 \times 10^{-14}\text{ W/Hz}$.
1. Xác định tỷ số năng lượng ký hiệu trung bình trên mật độ phổ tạp âm ($\langle E \rangle / N_0$) và năng lượng ký hiệu trung bình ($\langle E \rangle$) để duy trì xác suất lỗi ký hiệu $P_e = 10^{-6}$.
2. Tính chu kỳ ký hiệu ($T_o$) và tốc độ bit tối đa ($R_b$) mà hệ thống này có thể hỗ trợ.

> **Question #1: Tính tỷ số $\langle E \rangle / N_0$ và năng lượng ký hiệu trung bình $\langle E \rangle$**
>
> Với hệ thống OOK xung vuông thu bằng bộ thu tương quan lý tưởng, hãy tìm tỷ số $\langle E \rangle / N_0$ và năng lượng ký hiệu trung bình $\langle E \rangle$ khi biết mật độ phổ công suất tạp âm một phía $N_0 = 2.0 \times 10^{-14}\text{ W/Hz}$ và xác suất lỗi ký hiệu yêu cầu là $P_e = 10^{-6}$.

> **Answer #1: Tính tỷ số $\langle E \rangle / N_0$ và năng lượng ký hiệu trung bình $\langle E \rangle$**
>
> - **Công thức xác suất lỗi ký hiệu cho điều chế OOK tách sóng kết hợp (Mục 11.3.1, PT 11.5):**
>   $$P_e = \frac{1}{2} \left[ 1 - \text{erf}\left( \frac{1}{\sqrt{2}} \left(\frac{\langle E \rangle}{N_0}\right)^{1/2} \right) \right]$$
>   *(Lưu ý: Trong OOK, trạng thái bit $0$ tắt sóng mang nên $E_0 = 0$, hệ số tương quan $\rho = 0$, và năng lượng ký hiệu trung bình $\langle E \rangle = E_1 / 2$).*
> - **Tính toán từng bước:**
>   - Thay $P_e = 10^{-6}$ vào phương trình xác suất lỗi:
>     $$10^{-6} = \frac{1}{2} \left[ 1 - \text{erf}\left( \frac{1}{\sqrt{2}} \left(\frac{\langle E \rangle}{N_0}\right)^{1/2} \right) \right]$$
>     $$\implies \text{erf}\left( \frac{1}{\sqrt{2}} \left(\frac{\langle E \rangle}{N_0}\right)^{1/2} \right) = 1 - 2 \times 10^{-6} = 0.999998$$
>   - Tra bảng hàm sai số ngược $\text{erf}^{-1}(0.999998) \approx 3.361$:
>     $$\frac{1}{\sqrt{2}} \left(\frac{\langle E \rangle}{N_0}\right)^{1/2} = 3.361 \implies \frac{\langle E \rangle}{N_0} = 2 \times (3.361)^2 \approx 22.59$$
>   - Tính năng lượng ký hiệu trung bình với $N_0 = 2.0 \times 10^{-14}\text{ W/Hz}$:
>     $$\langle E \rangle = 22.59 \times (2.0 \times 10^{-14}) = 4.518 \times 10^{-13}\text{ J}$$
> - **Kết quả:**
>   $$\frac{\langle E \rangle}{N_0} \approx 22.59, \quad \langle E \rangle = 4.518 \times 10^{-13}\text{ J}$$

> **Question #2: Tính chu kỳ ký hiệu ($T_o$) và tốc độ bit tối đa ($R_b$)**
>
> Từ năng lượng ký hiệu trung bình $\langle E \rangle = 4.518 \times 10^{-13}\text{ J}$ và công suất sóng mang thu trung bình $C = 8.0\text{ nW}$, hãy xác định chu kỳ ký hiệu $T_o$ và tốc độ bit tối đa $R_b$ hệ thống hỗ trợ.

> **Answer #2: Tính chu kỳ ký hiệu ($T_o$) và tốc độ bit tối đa ($R_b$)**
>
> - **Quan hệ giữa công suất sóng mang trung bình và năng lượng ký hiệu (Mục 11.3.1, PT 11.6):**
>   $$C = \frac{\langle E \rangle}{T_o} \implies T_o = \frac{\langle E \rangle}{C}$$
> - **Tính toán từng bước:**
>   - Chu kỳ ký hiệu $T_o$ (với $C = 8.0\text{ nW} = 8.0 \times 10^{-9}\text{ W}$):
>     $$T_o = \frac{4.518 \times 10^{-13}}{8.0 \times 10^{-9}} = 5.6475 \times 10^{-5}\text{ s}$$
>   - Vì OOK là điều chế nhị phân ($M = 2$), mỗi ký hiệu mang đúng $1\text{ bit}$ thông tin ($1\text{ symbol} = 1\text{ bit}$), nên tốc độ bit tối đa bằng tốc độ ký hiệu:
>     $$R_b = R_s = \frac{1}{T_o} = \frac{1}{5.6475 \times 10^{-5}} \approx 17707\text{ bit/s} = 17.7\text{ kbit/s}$$
> - **Kết quả:**
>   $$R_b = 17.7\text{ kbit/s}$$

---

### Bài 11.2: Độ lệch pha tối thiểu và công suất sóng mang dư trong hệ thống BPSK

#### Đề bài

Một hệ thống thông tin BPSK hoạt động ở tốc độ $1.0\text{ Mbaud}$ với yêu cầu xác suất lỗi ký hiệu $P_e = 8 \times 10^{-7}$. Biên độ đỉnh của tín hiệu tại đầu vào của bộ thu tương quan lý tưởng là $150\text{ mV}$ và mật độ phổ công suất tạp âm một phía đo tại cùng điểm đó là $15\text{ pW/Hz}$. Trở kháng đầu vào của bộ thu tương quan là $50\,\Omega$.
1. Tính công suất sóng mang thu toàn phần ($P_c$) và năng lượng ký hiệu toàn phần ($E$) tại đầu vào bộ thu.
2. Xác định độ lệch pha tối thiểu ($\Delta\theta$) giữa hai trạng thái véc-tơ pha mà hệ thống phải sử dụng.
3. Tính công suất sóng mang dư ($P_{\text{res}}$) còn lại phục vụ cho mục đích khôi phục sóng mang ở máy thu.

> **Question #1: Tính công suất sóng mang thu toàn phần ($P_c$) và năng lượng ký hiệu toàn phần ($E$)**
>
> Xác định công suất sóng mang thu trung bình toàn phần $P_c$ và năng lượng ký hiệu toàn phần $E$ của tín hiệu BPSK có biên độ đỉnh $A = 150\text{ mV}$, tốc độ ký hiệu $R_s = 1.0\text{ Mbaud}$ trên trở kháng đầu vào $Z = 50\,\Omega$.

> **Answer #1: Tính công suất sóng mang thu toàn phần ($P_c$) và năng lượng ký hiệu toàn phần ($E$)**
>
> - **Công thức công suất tín hiệu hình sin trên tải trở kháng $Z$ và năng lượng ký hiệu:**
>   $$P_c = \frac{A^2}{2Z}, \quad E = P_c \cdot T_o = \frac{P_c}{R_s}$$
> - **Tính toán từng bước:**
>   - Đổi đơn vị: $A = 150\text{ mV} = 0.15\text{ V}$, $R_s = 1.0\text{ Mbaud} = 10^6\text{ symbol/s} \implies T_o = 1.0\,\mu\text{s} = 10^{-6}\text{ s}$.
>   - Công suất sóng mang thu toàn phần:
>     $$P_c = \frac{(0.15)^2}{2 \times 50} = \frac{0.0225}{100} = 2.25 \times 10^{-4}\text{ W} = 225\,\mu\text{W}$$
>   - Năng lượng ký hiệu toàn phần trong một chu kỳ $T_o$:
>     $$E = (2.25 \times 10^{-4}) \times 10^{-6} = 2.25 \times 10^{-10}\text{ J}$$
> - **Kết quả:**
>   $$P_c = 2.25 \times 10^{-4}\text{ W}, \quad E = 2.25 \times 10^{-10}\text{ J}$$

> **Question #2: Xác định độ lệch pha tối thiểu ($\Delta\theta$) giữa hai trạng thái pha**
>
> Với năng lượng ký hiệu toàn phần $E = 2.25 \times 10^{-10}\text{ J}$ và mật độ phổ công suất tạp âm một phía $N_0 = 15\text{ pW/Hz}$, hãy tìm chỉ số điều chế pha $m$ và góc lệch pha tối thiểu $\Delta\theta$ để duy trì $P_e = 8 \times 10^{-7}$.

> **Answer #2: Xác định độ lệch pha tối thiểu ($\Delta\theta$) giữa hai trạng thái pha**
>
> - **Công thức xác suất lỗi ký hiệu cho BPSK lệch pha $\Delta\theta$ bất kỳ (Mục 11.3.2, PT 11.11):**
>   $$P_e = \frac{1}{2} \left[ 1 - \text{erf}\left( m \left(\frac{E}{N_0}\right)^{1/2} \right) \right]$$
>   trong đó chỉ số điều chế pha $m = \sin\left(\frac{\Delta\theta}{2}\right)$.
> - **Tính toán từng bước:**
>   - Thay $P_e = 8 \times 10^{-7}$ vào biểu thức:
>     $$8 \times 10^{-7} = \frac{1}{2} \left[ 1 - \text{erf}\left( m \left(\frac{E}{N_0}\right)^{1/2} \right) \right]$$
>     $$\implies \text{erf}\left( m \left(\frac{E}{N_0}\right)^{1/2} \right) = 1 - 1.6 \times 10^{-6} = 0.9999984$$
>   - Tra bảng hàm sai số ngược $\text{erf}^{-1}(0.9999984) \approx 3.393$:
>     $$m \left(\frac{E}{N_0}\right)^{1/2} = 3.393$$
>   - Tính tỷ số $E/N_0$ với $N_0 = 15\text{ pW/Hz} = 15 \times 10^{-12}\text{ W/Hz}$:
>     $$\frac{E}{N_0} = \frac{2.25 \times 10^{-10}}{15 \times 10^{-12}} = 15 \implies \left(\frac{E}{N_0}\right)^{1/2} = \sqrt{15} \approx 3.873$$
>   - Suy ra chỉ số điều chế pha $m$:
>     $$m = \frac{3.393}{\sqrt{15}} \approx 0.8761$$
>   - Tính góc lệch pha tối thiểu $\Delta\theta$:
>     $$\frac{\Delta\theta}{2} = \arcsin(0.8761) \approx 61.17^\circ \implies \Delta\theta = 2 \times 61.17^\circ = 122.34^\circ \approx 122^\circ$$
> - **Kết quả:**
>   $$\Delta\theta \approx 122^\circ$$

> **Question #3: Tính công suất sóng mang dư ($P_{\text{res}}$) cho việc khôi phục sóng mang**
>
> Tính phần công suất sóng mang dư $P_{\text{res}}$ còn lại khi hệ thống hoạt động ở độ lệch pha tối thiểu $\Delta\theta \approx 122.34^\circ$ ($m \approx 0.8761$).

> **Answer #3: Tính công suất sóng mang dư ($P_{\text{res}}$) cho việc khôi phục sóng mang**
>
> - **Công thức phân tách công suất mang tin và công suất sóng mang dư (Mục 11.3.2, PT 11.12):**
>   - Công suất thành phần mang dữ liệu: $P_{\text{data}} = m^2 P_c = P_c \sin^2\left(\frac{\Delta\theta}{2}\right)$.
>   - Công suất sóng mang dư (thành phần đồng pha không đổi dùng để khóa pha khôi phục sóng mang):
>     $$P_{\text{res}} = P_c - P_{\text{data}} = P_c (1 - m^2) = P_c \cos^2\left(\frac{\Delta\theta}{2}\right)$$
> - **Tính toán từng bước:**
>   $$P_{\text{res}} = 2.25 \times 10^{-4} \times \left(1 - 0.8761^2\right) = 2.25 \times 10^{-4} \times 0.2325 \approx 5.23 \times 10^{-5}\text{ W}$$
> - **Kết quả:**
>   $$P_{\text{res}} = 5.23 \times 10^{-5}\text{ W}$$

---

### Bài tập 1: Ví dụ 11.4 – Tính toán CNR tối thiểu cho hệ thống MPSK không ISI (Theo sách _Digital Communications_, Chương 11)

#### Đề bài

Một hệ thống điều chế MPSK không có nhiễu xuyên ký tự (ISI-free) hoạt động với $2^N$ ký tự PSK trên một kênh truyền có băng thông $B = 120\text{ kHz}$. Tốc độ bit yêu cầu tối thiểu là $R_b = 900\text{ kbit/s}$. Xác định tỷ số sóng mang trên nhiễu ($\text{CNR}$ hay $C/N$) tối thiểu cần thiết để duy trì chất lượng thu với xác suất lỗi bit $P_b$ không vượt quá $10^{-6}$?

> **Question #1: Làm thế nào để xác định số mức điều chế $M$ tối thiểu (là lũy thừa nguyên của 2), tốc độ ký tự thực tế $R_s$, và tích số $T_o B$ cho hệ thống MPSK trong bài…**
>
> Làm thế nào để xác định số mức điều chế $M$ tối thiểu (là lũy thừa nguyên của 2), tốc độ ký tự thực tế $R_s$, và tích số $T_o B$ cho hệ thống MPSK trong bài toán trên?

> **Answer #1: Làm thế nào để xác định số mức điều chế $M$ tối thiểu (là lũy thừa nguyên của 2), tốc độ ký tự thực tế $R_s$, và tích số $T_o B$ cho hệ thống MPSK trong bài…**
>
> _Theo sách Digital Communications (Glover & Grant), Chương 11 (Ví dụ 11.4):_
>
> 1. **Tốc độ baud tối đa (không ISI):**
>
>     $$R_s = \frac{1}{T_o} = B$$
>
>     Do đó, tốc độ ký tự bị giới hạn bởi băng thông kênh: $R_s \le 120\text{ kbaud}$ ($\text{ksymbol/s}$).
>
> 2. **Entropy yêu cầu tối thiểu (**$H$**):**
>
>     $$H \ge \frac{R_b}{R_s} = \frac{900 \times 10^3}{120 \times 10^3} = 7.5\text{ bit/symbol}$$
> 3. **Số mức ký tự** $M$ **tối thiểu:** Vì $H \le \log_2 M \implies M \ge 2^H = 2^{7.5}$. Do $M$ phải là một lũy thừa nguyên của 2 nên ta chọn:
>
>     $$M = 2^8 = 256 \implies H = \log_2(256) = 8\text{ bit/symbol}$$
> 4. **Tốc độ ký tự thực tế (**$R_s$**) và tích số** $T_o B$**:**
>
>     $$R_s = \frac{R_b}{\log_2 M} = \frac{900 \times 10^3}{8} = 112.5 \times 10^3\text{ baud}$$
>
>     Chu kỳ ký tự $T_o$:
>
>     $$T_o = \frac{1}{R_s} = \frac{1}{112.5 \times 10^3} = 8.889 \times 10^{-6}\text{ s}$$
>
>     Suy ra tích số $T_o B$:
>
>     $$T_o B = 8.889 \times 10^{-6} \times 120 \times 10^3 = 1.067$$

> **Question #2: Từ các thông số đã tìm được ở trên và giả thiết sử dụng mã Gray, hãy tính xác suất lỗi ký tự $P_e$ và tỷ số $\text{CNR}$ ($C/N$) tối thiểu (theo đơn vị $\tex…**
>
> Từ các thông số đã tìm được ở trên và giả thiết sử dụng mã Gray, hãy tính xác suất lỗi ký tự $P_e$ và tỷ số $\text{CNR}$ ($C/N$) tối thiểu (theo đơn vị $\text{dB}$) mà hệ thống MPSK yêu cầu?

> **Answer #2: Từ các thông số đã tìm được ở trên và giả thiết sử dụng mã Gray, hãy tính xác suất lỗi ký tự $P_e$ và tỷ số $\text{CNR}$ ($C/N$) tối thiểu (theo đơn vị $\tex…**
>
> _Theo sách Digital Communications (Glover & Grant), Chương 11 (Ví dụ 11.4):_
>
> 1. **Xác suất lỗi ký tự (**$P_e$**) với mã Gray:**
>
>     $$P_e = P_b \log_2 M = 10^{-6} \times \log_2(256) = 8 \times 10^{-6}$$
> 2. **Công thức xác suất lỗi ký tự của MPSK:**
>
>     $$P_e = 1 - \text{erf}\left[ (T_o B)^{1/2} \sin\left(\frac{\pi}{M}\right) \left(\frac{C}{N}\right)^{1/2} \right]$$
> 3. **Biến đổi tìm tỷ số** $C/N$ **tối thiểu:**
>
>     $$\frac{C}{N} = \left[ \frac{\text{erf}^{-1}(1 - P_e)}{(T_o B)^{1/2} \sin\left(\frac{\pi}{M}\right)} \right]^2 = \left[ \frac{\text{erf}^{-1}(1 - 8 \times 10^{-6})}{(1.067)^{1/2} \sin\left(\frac{\pi}{256}\right)} \right]^2$$
>
>     Thay các giá trị số vào biểu thức:
>
>     $$\frac{C}{N} = \left[ \frac{\text{erf}^{-1}(0.999992)}{1.033 \sin\left(\frac{\pi}{256}\right)} \right]^2 = \left( \frac{3.157}{0.01268} \right)^2 = 61988$$
>
>     Quy đổi sang đơn vị decibel ($\text{dB}$):
>
>     $$\left(\frac{C}{N}\right)_{\text{dB}} = 10 \log_{10}(61988) = 47.9\text{ dB}$$

### Bài tập 2: Ví dụ 11.5 – Hiệu suất phổ và xác suất lỗi của hệ thống 16-QAM không ISI (Theo sách _Digital Communications_, Chương 11)

#### Đề bài

Tìm hiệu suất phổ tối đa của hệ thống điều chế 16-QAM không có nhiễu xuyên ký tự (ISI-free). Nếu duy trì điều kiện hiệu suất phổ tối đa này và tỷ số sóng mang trên nhiễu thu được là $\text{CNR} = 24.0\text{ dB}$, hãy tính xác suất lỗi ký tự $P_e$ do nhiễu gây ra và xác suất lỗi bit $P_b$ khi sử dụng mã hóa Gray?

> **Question #1: Công thức tính hiệu suất phổ $\eta_s$ của hệ thống điều chế số là gì và hiệu suất phổ tối đa đạt được cho 16-QAM không ISI bằng bao nhiêu?**
>
> Công thức tính hiệu suất phổ $\eta_s$ của hệ thống điều chế số là gì và hiệu suất phổ tối đa đạt được cho 16-QAM không ISI bằng bao nhiêu?

> **Answer #1: Công thức tính hiệu suất phổ $\eta_s$ của hệ thống điều chế số là gì và hiệu suất phổ tối đa đạt được cho 16-QAM không ISI bằng bao nhiêu?**
>
> _Theo sách Digital Communications (Glover & Grant), Chương 11 (Ví dụ 11.5):_
>
> - Hiệu suất phổ $\eta_s$ được định nghĩa là tỷ số giữa tốc độ truyền bit trên một đơn vị băng thông kênh truyền:
>
>     $$\eta_s = \frac{R_s H}{B} = \frac{H}{T_o B}\quad (\text{bit/s/Hz})$$
> - Để đạt hiệu suất phổ tối đa trong điều kiện không có ISI, ta có $T_o B = 1$ và mỗi ký tự mang lượng thông tin tối đa $H = \log_2 M$.
>
> - Với hệ thống 16-QAM ($M = 16$):
>
>     $$\eta_s = \log_2 M = \log_2(16) = 4\text{ bit/s/Hz}$$

> **Question #2: Tại mức $\text{CNR} = 24.0\text{ dB}$ và điều kiện $T_o B = 1$, xác suất lỗi ký tự $P_e$ và xác suất lỗi bit mã Gray $P_b$ của hệ thống 16-QAM được tính toán…**
>
> Tại mức $\text{CNR} = 24.0\text{ dB}$ và điều kiện $T_o B = 1$, xác suất lỗi ký tự $P_e$ và xác suất lỗi bit mã Gray $P_b$ của hệ thống 16-QAM được tính toán như thế nào (bao gồm phép xấp xỉ hàm lỗi)?

> **Answer #2: Tại mức $\text{CNR} = 24.0\text{ dB}$ và điều kiện $T_o B = 1$, xác suất lỗi ký tự $P_e$ và xác suất lỗi bit mã Gray $P_b$ của hệ thống 16-QAM được tính toán…**
>
> _Theo sách Digital Communications (Glover & Grant), Chương 11 (Ví dụ 11.5):_
>
> 1. **Quy đổi** $\text{CNR}$ **sang tỷ số tuyến tính:**
>
>     $$\frac{C}{N} = 10^{24.0/10} = 10^{2.4} = 251.2$$
> 2. **Tính xác suất lỗi ký tự (**$P_e$**) theo phương trình (11.45):** Với $M = 16$ ($\sqrt{M} = 4$) và $T_o B = 1$:
>
>     $$P_e = 2 \left\{ \frac{4 - 1}{4} \right\} \left[ 1 - \text{erf}\left( \sqrt{\frac{3}{2(16 - 1)}} (251.2)^{1/2} \right) \right] = 1.5 \left[ 1 - \text{erf}(5.012) \right]$$
> 3. **Áp dụng công thức xấp xỉ hàm** $\text{erf}(x)$ **cho đối số lớn (**$x \ge 4.0$**):**
>
>     $$\text{erf}(x) \approx 1 - \frac{e^{-x^2}}{\sqrt{\pi}\, x}$$
>
>     Thay $x = 5.012$ vào công thức tính $P_e$:
>
>     $$P_e = \frac{1.5\, e^{-5.012^2}}{\sqrt{\pi} \times 5.012} = 2.08 \times 10^{-12}$$
> 4. **Tính xác suất lỗi bit (**$P_b$**) với mã Gray:**
>
>     $$P_b = \frac{P_e}{\log_2 M} = \frac{2.08 \times 10^{-12}}{\log_2(16)} = \frac{2.08 \times 10^{-12}}{4} = 5.2 \times 10^{-13}$$

### Bài tập 3: Ví dụ 11.6 – Tính toán CNR tối thiểu cho hệ thống MQAM và so sánh với MPSK (Theo sách _Digital Communications_, Chương 11)

#### Đề bài

Lặp lại bài toán ở Ví dụ 11.4 ($B = 120\text{ kHz}$, $R_b = 900\text{ kbit/s}$, $P_b \le 10^{-6}$) nhưng sử dụng hệ thống điều chế MQAM thay cho MPSK. Tính toán giá trị $\text{CNR}$ tối thiểu mới và nhận xét về kết quả thu được so với Ví dụ 11.4.

> **Question #1: Hãy trình bày các bước tính toán tỷ số $\text{CNR}$ tối thiểu (theo $\text{dB}$) cho hệ thống 256-QAM để đảm bảo $P_b \le 10^{-6}$?**
>
> Hãy trình bày các bước tính toán tỷ số $\text{CNR}$ tối thiểu (theo $\text{dB}$) cho hệ thống 256-QAM để đảm bảo $P_b \le 10^{-6}$?

> **Answer #1: Hãy trình bày các bước tính toán tỷ số $\text{CNR}$ tối thiểu (theo $\text{dB}$) cho hệ thống 256-QAM để đảm bảo $P_b \le 10^{-6}$?**
>
> _Theo sách Digital Communications (Glover & Grant), Chương 11 (Ví dụ 11.6):_
>
> 1. **Giữ nguyên các thông số cơ bản từ Ví dụ 11.4:** Số mức ký tự tối thiểu vẫn là $M = 2^8 = 256$ ($\sqrt{M} = M^{1/2} = 16$), $\log_2 M = 8$, và tích số $T_o B = 1.067$.
>
> 2. **Sử dụng biểu thức xác suất lỗi bit** $P_b$ **của MQAM (phương trình 11.46b):**
>
>     $$P_b = \frac{2}{\log_2 M} \left\{ \frac{M^{1/2} - 1}{M^{1/2}} \right\} \left[ 1 - \text{erf}\left( \sqrt{\frac{3 T_o B}{2(M - 1)}} \left(\frac{C}{N}\right)^{1/2} \right) \right]$$
> 3. **Rút gọn và biến đổi tìm** $(C/N)^{1/2}$**:**
>
>     $$\left(\frac{C}{N}\right)^{1/2} = \frac{\text{erf}^{-1}\left( 1 - \dfrac{P_b}{\dfrac{2(M^{1/2} - 1)}{M^{1/2} \log_2 M}} \right)}{\sqrt{\dfrac{3 T_o B}{2(M - 1)}}} = \frac{\text{erf}^{-1}\left( 1 - \dfrac{10^{-6}}{\dfrac{2(16 - 1)}{16 \times 8}} \right)}{\sqrt{\dfrac{3 \times 1.067}{2 \times 255}}}$$
> 4. **Tính giá trị** $C/N$ **và quy đổi sang** $\text{dB}$**:**
>
>     $$\frac{C}{N} = \frac{\left[ \text{erf}^{-1}(1 - 10^{-6} \times 4.2667) \right]^2}{\left( \sqrt{0.0062764} \right)^2} = \frac{(3.251)^2}{0.0062764} = 1684$$
>
>     Quy đổi sang đơn vị decibel ($\text{dB}$):
>
>     $$\left(\frac{C}{N}\right)_{\text{dB}} = 10 \log_{10}(1684) = 32.3\text{ dB}$$

> **Question #2: So sánh kết quả $\text{CNR}$ yêu cầu giữa 256-QAM (Ví dụ 11.6) và 256-PSK (Ví dụ 11.4), đồng thời giải thích nguyên nhân vật lý/hình học của sự chênh lệch này?**
>
> So sánh kết quả $\text{CNR}$ yêu cầu giữa 256-QAM (Ví dụ 11.6) và 256-PSK (Ví dụ 11.4), đồng thời giải thích nguyên nhân vật lý/hình học của sự chênh lệch này?

> **Answer #2: So sánh kết quả $\text{CNR}$ yêu cầu giữa 256-QAM (Ví dụ 11.6) và 256-PSK (Ví dụ 11.4), đồng thời giải thích nguyên nhân vật lý/hình học của sự chênh lệch này?**
>
> - **Nhận xét theo sách Digital Communications (Glover & Grant), Chương 11 (Ví dụ 11.6):** Giá trị tỷ số tín hiệu trên nhiễu ($\text{SNR}$ hay $\text{CNR}$) yêu cầu của hệ thống **256-QAM (**$32.3\text{ dB}$**)** thấp hơn rất nhiều so với hệ thống **256-PSK (**$47.9\text{ dB}$**)** ở Ví dụ 11.4 (tiết kiệm được tới $15.6\text{ dB}$ công suất tín hiệu cho cùng tốc độ bit, băng thông và chất lượng $P_b = 10^{-6}$). Kết quả này hoàn toàn nhất quán với đồ thị so sánh hiệu năng trong Hình 11.21 của giáo trình.
>
> - **Giải thích bổ trợ (Kiến thức tự tổng hợp ngoài sách):** Về mặt hình học chòm sao tín hiệu (constellation):
>
>     - Trong **MPSK**, tất cả $M$ điểm tín hiệu đều bị ép nằm trên cùng một đường tròn bán kính không đổi (chỉ thay đổi pha). Khi $M$ tăng lên $256$, các điểm nằm rất sát nhau trên chu vi đường tròn, làm khoảng cách Euclid tối thiểu ($d_{\min}$) giữa hai ký tự lân cận giảm cực nhanh, khiến hệ thống rất nhạy cảm với nhiễu.
>
>     - Trong **MQAM**, các điểm tín hiệu được phân bố đều trên lưới vuông hai chiều (kết hợp cả biên độ và pha), tận dụng tốt không gian tín hiệu nên giữ được khoảng cách $d_{\min}$ lớn hơn nhiều so với MPSK ở cùng mức công suất trung bình.
