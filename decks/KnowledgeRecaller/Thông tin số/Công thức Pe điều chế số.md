# Thông Tin Số (Digital Communications)

## Chương 11: Điều chế thông dải tín hiệu sóng mang (Bandpass Modulation)

### Tổng hợp công thức xác suất lỗi ký hiệu ($P_e$) và xác suất lỗi bit ($P_b$)

#### Đề bài

Tổng hợp tất cả các công thức tính xác suất lỗi ký hiệu ($P_e$) và xác suất lỗi bit ($P_b$) cho từng kỹ thuật điều chế số xuất hiện trong Chương 11 (giáo trình *Digital Communications* – Ian A. Glover & Peter M. Grant), kèm theo mối liên hệ giữa năng lượng trên mỗi bit/ký hiệu ($E_b, E, \langle E \rangle$), mật độ phổ công suất tạp âm một phía ($N_0$) và tỷ số sóng mang trên tạp âm ($C/N$) trong điều kiện không có nhiễu xuyên ký tự (ISI-free).

> **Question #1: Công thức tổng quát cho điều chế nhị phân tách sóng kết hợp (Coherent Binary Signalling)**
>
> Công thức tổng quát tính xác suất lỗi $P_e$ ($= P_b$) cho mọi hệ thống điều chế nhị phân lý tưởng tách sóng kết hợp có hai ký hiệu đồng xác suất, đồng năng lượng là gì?

> **Answer #1: Công thức tổng quát cho điều chế nhị phân tách sóng kết hợp (Coherent Binary Signalling)**
>
> Với $\rho$ là hệ số tương quan chuẩn hóa giữa hai ký hiệu và $E = \langle E \rangle$ là năng lượng mỗi ký hiệu ($E_b$):
>
> - **Theo tỷ số $E/N_0$:**
>   $$P_e = P_b = \frac{1}{2}\left[1 - \text{erf}\left(\sqrt{\frac{1-\rho}{2}}\left(\frac{E}{N_0}\right)^{1/2}\right)\right] = \frac{1}{2}\text{erfc}\left(\sqrt{\frac{1-\rho}{2}\frac{E}{N_0}}\right)$$
> - **Theo tỷ số $C/N$:**
>   $$P_e = P_b = \frac{1}{2}\left[1 - \text{erf}\left(\sqrt{\frac{1-\rho}{2}}(T_o B)^{1/2}\left(\frac{C}{N}\right)^{1/2}\right)\right]$$
>
> | Kỹ thuật điều chế | Hệ số tương quan $\rho$ |
> |---|---|
> | OOK (BASK) | $\rho = 0$ (với $E$ thay bằng $\langle E \rangle = E_1/2$) |
> | BFSK trực giao (Orthogonal BFSK) | $\rho = 0$ |
> | BFSK tối ưu (Optimum BFSK) | $\rho = -\frac{2}{3\pi}$ (tại $2(f_2 - f_1)T_o = 1.43$) |
> | PRK (BPSK đối cực) | $\rho = -1$ |

> **Question #2: Điều chế khóa dịch biên độ nhị phân (BASK / OOK - On-Off Keying)**
>
> Các công thức tính $P_e$ ($= P_b$) cho điều chế OOK tách sóng kết hợp (theo $E_1$, $\langle E \rangle$ và $C/N$) và mức suy giảm khi tách sóng không kết hợp là gì?

> **Answer #2: Điều chế khóa dịch biên độ nhị phân (BASK / OOK - On-Off Keying)**
>
> Trong OOK, bit `1` có năng lượng $E_1$, bit `0` có năng lượng $E_0 = 0$, nên năng lượng trung bình mỗi ký hiệu là $\langle E \rangle = \frac{1}{2}E_1$:
>
> - **Theo năng lượng xung khác không ($E_1$):**
>   $$P_e = P_b = \frac{1}{2}\left[1 - \text{erf}\left(\frac{1}{2}\left(\frac{E_1}{N_0}\right)^{1/2}\right)\right]$$
> - **Theo năng lượng trung bình mỗi ký hiệu ($\langle E \rangle = E_b$):**
>   $$P_e = P_b = \frac{1}{2}\left[1 - \text{erf}\left(\frac{1}{\sqrt{2}}\left(\frac{\langle E \rangle}{N_0}\right)^{1/2}\right)\right] = \frac{1}{2}\text{erfc}\left(\sqrt{\frac{1}{2}\frac{\langle E \rangle}{N_0}}\right)$$
> - **Theo tỷ số sóng mang trên tạp âm ($C/N$):**
>   $$P_e = P_b = \frac{1}{2}\left[1 - \text{erf}\left(\frac{(T_o B)^{1/2}}{\sqrt{2}}\left(\frac{C}{N}\right)^{1/2}\right)\right] = \frac{1}{2}\text{erfc}\left(\sqrt{\frac{T_o B}{2}\frac{C}{N}}\right)$$
> - **Tách sóng không kết hợp (Incoherent OOK):** Chịu suy giảm hiệu năng tương đương mức phạt khoảng **$1\text{ dB}$** về $C/N$ tại mức $P_e = 10^{-4}$ so với tách sóng kết hợp.

> **Question #3: Điều chế khóa dịch pha nhị phân (BPSK và PRK - Phase Reversal Keying)**
>
> Các công thức tính $P_e$ ($= P_b$) cho PRK (lệch pha $180^\circ$) và BPSK tổng quát (lệch pha $\Delta\theta < 180^\circ$ có sóng mang dư) là gì?

> **Answer #3: Điều chế khóa dịch pha nhị phân (BPSK và PRK - Phase Reversal Keying)**
>
> - **Trường hợp PRK ($\Delta\theta = 180^\circ$, $\rho = -1$, $E = \langle E \rangle = E_b$):**
>   $$P_e = P_b = \frac{1}{2}\left[1 - \text{erf}\left(\left(\frac{E}{N_0}\right)^{1/2}\right)\right] = \frac{1}{2}\text{erfc}\left(\sqrt{\frac{E}{N_0}}\right)$$
>   $$P_e = P_b = \frac{1}{2}\left[1 - \text{erf}\left((T_o B)^{1/2}\left(\frac{C}{N}\right)^{1/2}\right)\right] = \frac{1}{2}\text{erfc}\left(\sqrt{T_o B\frac{C}{N}}\right)$$
> - **Trường hợp BPSK tổng quát ($\Delta\theta < 180^\circ$):**
>   Đặt chỉ số điều chế $m = \sin\left(\frac{\Delta\theta}{2}\right) = \sqrt{\frac{1}{2}(1 - \rho)}$ với $\rho = \cos\Delta\theta$:
>   $$P_e = P_b = \frac{1}{2}\left[1 - \text{erf}\left(m\left(\frac{E}{N_0}\right)^{1/2}\right)\right] = \frac{1}{2}\left[1 - \text{erf}\left(\frac{\sqrt{1-\rho}}{\sqrt{2}}\left(\frac{E}{N_0}\right)^{1/2}\right)\right]$$
>   (Khi tính theo $C/N$, thay $C$ bằng công suất mang tin $C m^2$.)

> **Question #4: Điều chế khóa dịch tần số nhị phân (BFSK - Binary Frequency Shift Keying)**
>
> Các công thức tính $P_e$ ($= P_b$) cho BFSK trực giao, BFSK không trực giao (tổng quát) và lưu ý về tách sóng không kết hợp là gì?

> **Answer #4: Điều chế khóa dịch tần số nhị phân (BFSK - Binary Frequency Shift Keying)**
>
> - **BFSK trực giao ($\rho = 0$, $E = \langle E \rangle = E_b$, tách sóng kết hợp):**
>   $$P_e = P_b = \frac{1}{2}\left[1 - \text{erf}\left(\frac{1}{\sqrt{2}}\left(\frac{E}{N_0}\right)^{1/2}\right)\right] = \frac{1}{2}\text{erfc}\left(\sqrt{\frac{1}{2}\frac{E}{N_0}}\right)$$
>   $$P_e = P_b = \frac{1}{2}\left[1 - \text{erf}\left(\frac{(T_o B)^{1/2}}{\sqrt{2}}\left(\frac{C}{N}\right)^{1/2}\right)\right] = \frac{1}{2}\text{erfc}\left(\sqrt{\frac{T_o B}{2}\frac{C}{N}}\right)$$
> - **BFSK tổng quát (không trực giao):**
>   Với hệ số tương quan $\rho = \frac{\sin[\pi(f_2 - f_1)T_o]\cos[\pi(f_2 - f_1)T_o]}{\pi(f_2 - f_1)T_o}$:
>   $$P_e = P_b = \frac{1}{2}\left[1 - \text{erf}\left(\sqrt{\frac{1-\rho}{2}}\left(\frac{E}{N_0}\right)^{1/2}\right)\right]$$
>   Tại điểm tối ưu $2(f_2 - f_1)T_o = 1.43 \Rightarrow \rho = -\frac{2}{3\pi}$ (tiết kiệm $0.8\text{ dB}$ so với trực giao).
> - **Tách sóng không kết hợp (Incoherent BFSK):** Yêu cầu khoảng cách tần số tối thiểu $2(f_2 - f_1)T_o = 2$ (Sunde's FSK) và chịu mức phạt khoảng **$1\text{ dB}$** về $C/N$ tại $P_e = 10^{-4}$ so với tách sóng kết hợp.

> **Question #5: Điều chế PSK mã hóa vi sai (DEPSK & DPSK)**
>
> Công thức tính xác suất lỗi $P_e'$ ($= P_b'$) cho DEPSK (tách sóng kết hợp có giải mã vi sai) và đặc điểm suy giảm của DPSK (tách sóng kết hợp vi sai) là gì?

> **Answer #5: Điều chế PSK mã hóa vi sai (DEPSK & DPSK)**
>
> - **DEPSK (Differentially Encoded PSK):**
>   Với $P_e$ là xác suất lỗi của PSK kết hợp không mã hóa:
>   $$P_e' = P_b' = 2P_e(1 - P_e) = 2\left(P_e - P_e^2\right)$$
> - **DPSK (Differential PSK):**
>   Dùng ký hiệu trước làm chuẩn pha nên nhiễu hơn DEPSK, nhưng do tạp âm giữa hai ký hiệu liền kề có tương quan nên mức suy giảm thực tế chỉ khoảng **$1\text{ dB}$** về $C/N$ (nhỏ hơn mức $3\text{ dB}$ lý thuyết).

> **Question #6: Điều chế khóa dịch pha nhiều mức (M-PSK)**
>
> Các công thức xấp xỉ tính xác suất lỗi ký hiệu ($P_e$) và xác suất lỗi bit ($P_b$) cho hệ thống M-PSK ($M \ge 4$) dùng mã Gray là gì?

> **Answer #6: Điều chế khóa dịch pha nhiều mức (M-PSK)**
>
> Với $E = E_b \log_2 M$ là năng lượng mỗi ký hiệu ($M \ge 4$):
>
> - **Xác suất lỗi ký hiệu ($P_e$):**
>   $$P_e \approx 1 - \text{erf}\left[\sin\left(\frac{\pi}{M}\right)\left(\frac{E}{N_0}\right)^{1/2}\right] = 1 - \text{erf}\left[(T_o B)^{1/2}\sin\left(\frac{\pi}{M}\right)\left(\frac{C}{N}\right)^{1/2}\right]$$
>   *(Lưu ý: Công thức xấp xỉ này cho giá trị gấp đôi kết quả đúng nếu thay $M = 2$).*
> - **Xác suất lỗi bit ($P_b$) khi ánh xạ mã Gray ($P_b \approx \frac{P_e}{\log_2 M}$):**
>   $$P_b \approx \frac{1}{\log_2 M}\left\{1 - \text{erf}\left[\sin\left(\frac{\pi}{M}\right)\sqrt{\log_2 M}\left(\frac{E_b}{N_0}\right)^{1/2}\right]\right\}$$
>   $$P_b \approx \frac{1}{\log_2 M}\left\{1 - \text{erf}\left[(T_o B)^{1/2}\sin\left(\frac{\pi}{M}\right)\left(\frac{C}{N}\right)^{1/2}\right]\right\}$$

> **Question #7: Điều chế biên độ cầu phương nhiều mức (M-QAM)**
>
> Các công thức tính xác suất lỗi ký hiệu ($P_e$) và xác suất lỗi bit ($P_b$) cho M-QAM chòm sao vuông ($M$ chẵn, ánh xạ mã Gray) là gì?

> **Answer #7: Điều chế biên độ cầu phương nhiều mức (M-QAM)**
>
> Với năng lượng ký hiệu trung bình $\langle E \rangle = \frac{1}{3}\left(\frac{\Delta V}{2}\right)^2 (M - 1)T_o$ và $E_b = \frac{\langle E \rangle}{\log_2 M}$:
>
> - **Xác suất lỗi ký hiệu ($P_e$):**
>   $$P_e = 2\left(\frac{M^{1/2} - 1}{M^{1/2}}\right)\left[1 - \text{erf}\left(\sqrt{\frac{3}{2(M-1)}}\left(\frac{\langle E \rangle}{N_0}\right)^{1/2}\right)\right]$$
>   $$P_e = 2\left(\frac{M^{1/2} - 1}{M^{1/2}}\right)\left[1 - \text{erf}\left(\sqrt{\frac{3 T_o B}{2(M-1)}}\left(\frac{C}{N}\right)^{1/2}\right)\right]$$
> - **Xác suất lỗi bit ($P_b$) khi dùng mã Gray ($P_b \approx \frac{P_e}{\log_2 M}$):**
>   $$P_b \approx \frac{2}{\log_2 M}\left(\frac{M^{1/2} - 1}{M^{1/2}}\right)\left[1 - \text{erf}\left(\sqrt{\frac{3\log_2 M}{2(M-1)}}\left(\frac{E_b}{N_0}\right)^{1/2}\right)\right]$$
>   $$P_b \approx \frac{2}{\log_2 M}\left(\frac{M^{1/2} - 1}{M^{1/2}}\right)\left[1 - \text{erf}\left(\sqrt{\frac{3 T_o B}{2(M-1)}}\left(\frac{C}{N}\right)^{1/2}\right)\right]$$

> **Question #8: Điều chế khóa dịch pha cầu phương (QPSK và OQPSK)**
>
> Công thức tính xác suất lỗi bit ($P_b$) và xác suất lỗi ký hiệu chính xác ($P_e$) cho QPSK và Offset QPSK (OQPSK) là gì?

> **Answer #8: Điều chế khóa dịch pha cầu phương (QPSK và OQPSK)**
>
> Hai kênh trực giao $I$ và $Q$ hoạt động độc lập như hai kênh PRK với $T_o = 2T_b$, nên hiệu năng lỗi bit của QPSK và OQPSK giống hệt PRK (BPSK):
>
> - **Xác suất lỗi bit ($P_b$):**
>   $$P_b = \frac{1}{2}\left[1 - \text{erf}\left(\left(\frac{E_b}{N_0}\right)^{1/2}\right)\right] = \frac{1}{2}\left[1 - \text{erf}\left((T_b B)^{1/2}\left(\frac{C}{N}\right)^{1/2}\right)\right]$$
>   *(Lưu ý: $T_b B = \frac{1}{2} T_o B$, nên băng thông Nyquist tối thiểu $T_o B = 1.0$ tương ứng $T_b B = 0.5$).*
> - **Xác suất lỗi ký hiệu chính xác ($P_e$):**
>   $$P_e = 2P_b(1 - P_b) + P_b^2 = 2P_b - P_b^2$$

> **Question #9: Điều chế khóa dịch tối thiểu (MSK và FFSK)**
>
> Công thức tính xác suất lỗi bit ($P_b$) cho MSK tách sóng kết hợp và ảnh hưởng khi tiền mã hóa vi sai (FFSK) là gì?

> **Answer #9: Điều chế khóa dịch tối thiểu (MSK và FFSK)**
>
> - **MSK tách sóng kết hợp (Coherent MSK):** Do bảo toàn tính trực giao giữa hai nhánh $I$ và $Q$, xác suất lỗi bit $P_b$ của MSK giống hệt QPSK và PRK:
>   $$P_b = \frac{1}{2}\left[1 - \text{erf}\left(\left(\frac{E_b}{N_0}\right)^{1/2}\right)\right] = \frac{1}{2}\left[1 - \text{erf}\left((T_b B)^{1/2}\left(\frac{C}{N}\right)^{1/2}\right)\right]$$
> - **FFSK (MSK có tiền mã hóa vi sai):** Chịu mức suy giảm hiệu năng $P_b$ tương tự như DEPSK:
>   $$P_b' = 2(P_b - P_b^2)$$

> **Question #10: Điều chế trực giao nhiều mức (M-FSK & Orthogonal Code Signalling)**
>
> Các công thức giới hạn trên của xác suất lỗi ký hiệu ($P_e$) và công thức chuyển đổi sang xác suất lỗi bit ($P_b$) cho hệ thống tín hiệu trực giao $M$-mức tách sóng kết hợp là gì?

> **Answer #10: Điều chế trực giao nhiều mức (M-FSK & Orthogonal Code Signalling)**
>
> Với $E = E_b \log_2 M$ là năng lượng mỗi ký hiệu trực giao đồng năng lượng, đồng xác suất:
>
> - **Giới hạn trên của $P_e$ theo Union Bound:**
>   $$P_e \le \frac{1}{2}(M - 1)\left[1 - \text{erf}\left(\sqrt{\frac{E}{2N_0}}\right)\right]$$
> - **Giới hạn trên chặt hơn của $P_e$ theo Hughes Bound:**
>   $$P_e \le 1 - \left\{\frac{1}{2}\left[1 + \text{erf}\left(\sqrt{\frac{E}{2N_0}}\right)\right]\right\}^{M-1}$$
> - **Xác suất lỗi bit ($P_b$) từ $P_e$:**
>   $$P_b = \frac{M/2}{M - 1} P_e$$
```[cite: 1, 5, 6, 8, 9, 14, 15, 19, 22, 24, 25, 26, 29, 36, 37, 41, 52]