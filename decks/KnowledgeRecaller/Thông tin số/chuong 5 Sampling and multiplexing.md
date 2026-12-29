# Truyền thông số (Digital Communications)

## Chương 5: Lấy mẫu, Ghép kênh và Điều chế xung mã (Sampling, Multiplexing and PCM)

### Bài 5.1: Thiết kế và tính toán băng thông hệ thống ghép kênh FDM & TDM

#### Đề bài

* **(a)** Phác thảo thiết kế hệ thống TDM và FDM, mỗi hệ thống phục vụ $N = 12$ kênh thoại có băng thông $B = 4\text{ kHz}$.
* **(b)** Đối với trường hợp TDM, chỉ ra cách truyền thông tin sử dụng: (i) PAM; (ii) PPM; (iii) PCM.
* **(c)** Tính toán băng thông yêu cầu cho các hệ thống FDM và TDM ở trên. Giả sử hệ thống TDM sử dụng PPM với độ phân giải $2\%$.

> **Question #1: Thiết kế sơ đồ khối hệ thống FDM 12 kênh thoại**
>
> Phác thảo sơ đồ khối (phía phát và phía thu) và trình bày nguyên lý hoạt động của hệ thống ghép kênh phân chia theo tần số (FDM) cho $N = 12$ kênh thoại có băng thông $4\text{ kHz}$.

> **Answer #1: Thiết kế sơ đồ khối hệ thống FDM 12 kênh thoại**
>
> **Nguyên lý hoạt động (Theo sách *Digital Communications*, Glover & Grant, Mục 5.4):**
> - **Phía phát:** $12$ tín hiệu thoại băng gốc $g_1(t), \dots, g_{12}(t)$ (đã qua bộ lọc thông thấp giới hạn băng tần $4\text{ kHz}$) được đưa vào $12$ bộ trộn tần (điều chế biên độ) với các tần số sóng mang cách đều nhau $4\text{ kHz}$ (ví dụ $f_1, f_2, \dots, f_{12}$). Sau mỗi bộ trộn có một bộ lọc dải biên đơn (SSB filter) để tách lấy một dải biên duy nhất (tránh chồng lấn phổ), sau đó cộng tuyến tính ($\Sigma$) để truyền chung trên một kênh vật lý.
> - **Phía thu:** Sử dụng $12$ bộ lọc thông dải (BPF) mắc song song để tách riêng từng kênh tần số, tiếp theo là $12$ bộ giải điều chế đồng bộ và bộ lọc thông thấp (LPF) để khôi phục lại tín hiệu thoại băng gốc ban đầu.
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 760 280" width="760" height="280">
>   <defs>
>     <marker id="arrow" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse">
>       <path d="M 0 1 L 10 5 L 0 9 z" fill="currentColor"/>
>     </marker>
>   </defs>
>   <rect x="5" y="5" width="750" height="270" rx="8" fill="none" stroke="currentColor" stroke-width="1.5"/>
>   <text x="380" y="25" font-family="Arial, sans-serif" font-size="13" font-weight="bold" text-anchor="middle" fill="currentColor">SƠ ĐỒ KHỐI HỆ THỐNG FDM 12 KÊNH THOẠI (SSB)</text>
>   <text x="180" y="45" font-family="Arial, sans-serif" font-size="11" font-weight="bold" text-anchor="middle" fill="currentColor">PHÍA PHÁT (TRANSMITTER)</text>
>   <text x="580" y="45" font-family="Arial, sans-serif" font-size="11" font-weight="bold" text-anchor="middle" fill="currentColor">PHÍA THU (RECEIVER)</text>
>   <text x="15" y="75" font-family="Arial, sans-serif" font-size="11" fill="currentColor">g₁(t)</text>
>   <line x1="42" y1="71" x2="65" y2="71" stroke="currentColor" stroke-width="1.2" marker-end="url(#arrow)"/>
>   <rect x="67" y="58" width="42" height="26" rx="4" fill="none" stroke="currentColor" stroke-width="1.2"/>
>   <text x="88" y="75" font-family="Arial, sans-serif" font-size="10" text-anchor="middle" fill="currentColor">LPF</text>
>   <line x1="109" y1="71" x2="132" y2="71" stroke="currentColor" stroke-width="1.2" marker-end="url(#arrow)"/>
>   <circle cx="145" cy="71" r="11" fill="none" stroke="currentColor" stroke-width="1.2"/>
>   <line x1="138" y1="64" x2="152" y2="78" stroke="currentColor" stroke-width="1.2"/>
>   <line x1="152" y1="64" x2="138" y2="78" stroke="currentColor" stroke-width="1.2"/>
>   <text x="145" y="94" font-family="Arial, sans-serif" font-size="9" text-anchor="middle" fill="currentColor">cos(ω₁t)</text>
>   <line x1="156" y1="71" x2="178" y2="71" stroke="currentColor" stroke-width="1.2" marker-end="url(#arrow)"/>
>   <rect x="180" y="58" width="54" height="26" rx="4" fill="none" stroke="currentColor" stroke-width="1.2"/>
>   <text x="207" y="75" font-family="Arial, sans-serif" font-size="10" text-anchor="middle" fill="currentColor">SSB BPF</text>
>   <line x1="234" y1="71" x2="278" y2="142" stroke="currentColor" stroke-width="1.2" marker-end="url(#arrow)"/>
>   <text x="15" y="135" font-family="Arial, sans-serif" font-size="11" fill="currentColor">g₂(t)</text>
>   <line x1="42" y1="131" x2="65" y2="131" stroke="currentColor" stroke-width="1.2" marker-end="url(#arrow)"/>
>   <rect x="67" y="118" width="42" height="26" rx="4" fill="none" stroke="currentColor" stroke-width="1.2"/>
>   <text x="88" y="135" font-family="Arial, sans-serif" font-size="10" text-anchor="middle" fill="currentColor">LPF</text>
>   <line x1="109" y1="131" x2="132" y2="131" stroke="currentColor" stroke-width="1.2" marker-end="url(#arrow)"/>
>   <circle cx="145" cy="131" r="11" fill="none" stroke="currentColor" stroke-width="1.2"/>
>   <line x1="138" y1="124" x2="152" y2="138" stroke="currentColor" stroke-width="1.2"/>
>   <line x1="152" y1="124" x2="138" y2="138" stroke="currentColor" stroke-width="1.2"/>
>   <text x="145" y="154" font-family="Arial, sans-serif" font-size="9" text-anchor="middle" fill="currentColor">cos(ω₂t)</text>
>   <line x1="156" y1="131" x2="178" y2="131" stroke="currentColor" stroke-width="1.2" marker-end="url(#arrow)"/>
>   <rect x="180" y="118" width="54" height="26" rx="4" fill="none" stroke="currentColor" stroke-width="1.2"/>
>   <text x="207" y="135" font-family="Arial, sans-serif" font-size="10" text-anchor="middle" fill="currentColor">SSB BPF</text>
>   <line x1="234" y1="131" x2="273" y2="152" stroke="currentColor" stroke-width="1.2" marker-end="url(#arrow)"/>
>   <text x="145" y="182" font-family="Arial, sans-serif" font-size="14" font-weight="bold" text-anchor="middle" fill="currentColor">⋮</text>
>   <text x="12" y="225" font-family="Arial, sans-serif" font-size="11" fill="currentColor">g₁₂(t)</text>
>   <line x1="42" y1="221" x2="65" y2="221" stroke="currentColor" stroke-width="1.2" marker-end="url(#arrow)"/>
>   <rect x="67" y="208" width="42" height="26" rx="4" fill="none" stroke="currentColor" stroke-width="1.2"/>
>   <text x="88" y="225" font-family="Arial, sans-serif" font-size="10" text-anchor="middle" fill="currentColor">LPF</text>
>   <line x1="109" y1="221" x2="132" y2="221" stroke="currentColor" stroke-width="1.2" marker-end="url(#arrow)"/>
>   <circle cx="145" cy="221" r="11" fill="none" stroke="currentColor" stroke-width="1.2"/>
>   <line x1="138" y1="214" x2="152" y2="228" stroke="currentColor" stroke-width="1.2"/>
>   <line x1="152" y1="214" x2="138" y2="228" stroke="currentColor" stroke-width="1.2"/>
>   <text x="145" y="244" font-family="Arial, sans-serif" font-size="9" text-anchor="middle" fill="currentColor">cos(ω₁₂t)</text>
>   <line x1="156" y1="221" x2="178" y2="221" stroke="currentColor" stroke-width="1.2" marker-end="url(#arrow)"/>
>   <rect x="180" y="208" width="54" height="26" rx="4" fill="none" stroke="currentColor" stroke-width="1.2"/>
>   <text x="207" y="225" font-family="Arial, sans-serif" font-size="10" text-anchor="middle" fill="currentColor">SSB BPF</text>
>   <line x1="234" y1="221" x2="278" y2="168" stroke="currentColor" stroke-width="1.2" marker-end="url(#arrow)"/>
>   <circle cx="290" cy="155" r="15" fill="none" stroke="currentColor" stroke-width="1.5"/>
>   <text x="290" y="160" font-family="Arial, sans-serif" font-size="14" font-weight="bold" text-anchor="middle" fill="currentColor">Σ</text>
>   <line x1="305" y1="155" x2="342" y2="155" stroke="currentColor" stroke-width="1.5" marker-end="url(#arrow)"/>
>   <rect x="344" y="138" width="72" height="34" rx="5" fill="none" stroke="currentColor" stroke-width="1.5"/>
>   <text x="380" y="153" font-family="Arial, sans-serif" font-size="10" font-weight="bold" text-anchor="middle" fill="currentColor">Kênh truyền</text>
>   <text x="380" y="165" font-family="Arial, sans-serif" font-size="9" text-anchor="middle" fill="currentColor">(B = 48 kHz)</text>
>   <line x1="416" y1="155" x2="452" y2="155" stroke="currentColor" stroke-width="1.5"/>
>   <line x1="452" y1="71" x2="452" y2="221" stroke="currentColor" stroke-width="1.5"/>
>   <line x1="452" y1="71" x2="480" y2="71" stroke="currentColor" stroke-width="1.2" marker-end="url(#arrow)"/>
>   <rect x="482" y="58" width="52" height="26" rx="4" fill="none" stroke="currentColor" stroke-width="1.2"/>
>   <text x="508" y="75" font-family="Arial, sans-serif" font-size="10" text-anchor="middle" fill="currentColor">BPF 1</text>
>   <line x1="534" y1="71" x2="558" y2="71" stroke="currentColor" stroke-width="1.2" marker-end="url(#arrow)"/>
>   <circle cx="571" cy="71" r="11" fill="none" stroke="currentColor" stroke-width="1.2"/>
>   <line x1="564" y1="64" x2="578" y2="78" stroke="currentColor" stroke-width="1.2"/>
>   <line x1="578" y1="64" x2="564" y2="78" stroke="currentColor" stroke-width="1.2"/>
>   <text x="571" y="94" font-family="Arial, sans-serif" font-size="9" text-anchor="middle" fill="currentColor">cos(ω₁t)</text>
>   <line x1="582" y1="71" x2="606" y2="71" stroke="currentColor" stroke-width="1.2" marker-end="url(#arrow)"/>
>   <rect x="608" y="58" width="44" height="26" rx="4" fill="none" stroke="currentColor" stroke-width="1.2"/>
>   <text x="630" y="75" font-family="Arial, sans-serif" font-size="10" text-anchor="middle" fill="currentColor">LPF</text>
>   <line x1="652" y1="71" x2="682" y2="71" stroke="currentColor" stroke-width="1.2" marker-end="url(#arrow)"/>
>   <text x="712" y="75" font-family="Arial, sans-serif" font-size="11" fill="currentColor">g₁(t)</text>
>   <line x1="452" y1="131" x2="480" y2="131" stroke="currentColor" stroke-width="1.2" marker-end="url(#arrow)"/>
>   <rect x="482" y="118" width="52" height="26" rx="4" fill="none" stroke="currentColor" stroke-width="1.2"/>
>   <text x="508" y="135" font-family="Arial, sans-serif" font-size="10" text-anchor="middle" fill="currentColor">BPF 2</text>
>   <line x1="534" y1="131" x2="558" y2="131" stroke="currentColor" stroke-width="1.2" marker-end="url(#arrow)"/>
>   <circle cx="571" cy="131" r="11" fill="none" stroke="currentColor" stroke-width="1.2"/>
>   <line x1="564" y1="124" x2="578" y2="138" stroke="currentColor" stroke-width="1.2"/>
>   <line x1="578" y1="124" x2="564" y2="138" stroke="currentColor" stroke-width="1.2"/>
>   <text x="571" y="154" font-family="Arial, sans-serif" font-size="9" text-anchor="middle" fill="currentColor">cos(ω₂t)</text>
>   <line x1="582" y1="131" x2="606" y2="131" stroke="currentColor" stroke-width="1.2" marker-end="url(#arrow)"/>
>   <rect x="608" y="118" width="44" height="26" rx="4" fill="none" stroke="currentColor" stroke-width="1.2"/>
>   <text x="630" y="135" font-family="Arial, sans-serif" font-size="10" text-anchor="middle" fill="currentColor">LPF</text>
>   <line x1="652" y1="131" x2="682" y2="131" stroke="currentColor" stroke-width="1.2" marker-end="url(#arrow)"/>
>   <text x="712" y="135" font-family="Arial, sans-serif" font-size="11" fill="currentColor">g₂(t)</text>
>   <text x="571" y="182" font-family="Arial, sans-serif" font-size="14" font-weight="bold" text-anchor="middle" fill="currentColor">⋮</text>
>   <line x1="452" y1="221" x2="480" y2="221" stroke="currentColor" stroke-width="1.2" marker-end="url(#arrow)"/>
>   <rect x="482" y="208" width="52" height="26" rx="4" fill="none" stroke="currentColor" stroke-width="1.2"/>
>   <text x="508" y="225" font-family="Arial, sans-serif" font-size="10" text-anchor="middle" fill="currentColor">BPF 12</text>
>   <line x1="534" y1="221" x2="558" y2="221" stroke="currentColor" stroke-width="1.2" marker-end="url(#arrow)"/>
>   <circle cx="571" cy="221" r="11" fill="none" stroke="currentColor" stroke-width="1.2"/>
>   <line x1="564" y1="214" x2="578" y2="228" stroke="currentColor" stroke-width="1.2"/>
>   <line x1="578" y1="214" x2="564" y2="228" stroke="currentColor" stroke-width="1.2"/>
>   <text x="571" y="244" font-family="Arial, sans-serif" font-size="9" text-anchor="middle" fill="currentColor">cos(ω₁₂t)</text>
>   <line x1="582" y1="221" x2="606" y2="221" stroke="currentColor" stroke-width="1.2" marker-end="url(#arrow)"/>
>   <rect x="608" y="208" width="44" height="26" rx="4" fill="none" stroke="currentColor" stroke-width="1.2"/>
>   <text x="630" y="225" font-family="Arial, sans-serif" font-size="10" text-anchor="middle" fill="currentColor">LPF</text>
>   <line x1="652" y1="221" x2="682" y2="221" stroke="currentColor" stroke-width="1.2" marker-end="url(#arrow)"/>
>   <text x="714" y="225" font-family="Arial, sans-serif" font-size="11" fill="currentColor">g₁₂(t)</text>
> </svg>

> **Question #2: Thiết kế sơ đồ khối hệ thống TDM 12 kênh thoại**
>
> Phác thảo sơ đồ khối (phía phát và phía thu) và trình bày nguyên lý hoạt động của hệ thống ghép kênh phân chia theo thời gian (TDM) cho $N = 12$ kênh thoại có băng thông $4\text{ kHz}$.

> **Answer #2: Thiết kế sơ đồ khối hệ thống TDM 12 kênh thoại**
>
> **Nguyên lý hoạt động (Theo sách *Digital Communications*, Glover & Grant, Mục 5.2 & 5.4):**
> - **Phía phát:** $12$ tín hiệu thoại đi qua $12$ bộ lọc chống chồng phổ (Anti-aliasing LPF, tần số cắt $f_H \le 4\text{ kHz}$). Bộ chuyển mạch lấy mẫu xoay vòng (Commutator) quét lần lượt qua $12$ kênh với chu kỳ khung $T_s = \frac{1}{2f_H} = \frac{1}{8\text{ kHz}} = 125\text{ }\mu\text{s}$. Mỗi kênh được cấp một khe thời gian $T_{\text{slot}} = \frac{125\text{ }\mu\text{s}}{12} \approx 10.42\text{ }\mu\text{s}$ để ghép xen kẽ các mẫu vào một luồng tín hiệu duy nhất.
> - **Phía thu:** Bộ phân kênh (Decommutator) hoạt động đồng bộ xung nhịp (Clock/Sync) với phía phát để phân chia các khe thời gian về lại $12$ nhánh tương ứng. Mỗi nhánh đi qua bộ lọc khôi phục (Reconstruction LPF) để tái tạo dạng sóng tương tự liên tục.
>
> <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 760 270" width="760" height="270">
>   <defs>
>     <marker id="arrow2" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse">
>       <path d="M 0 1 L 10 5 L 0 9 z" fill="currentColor"/>
>     </marker>
>   </defs>
>   <rect x="5" y="5" width="750" height="260" rx="8" fill="none" stroke="currentColor" stroke-width="1.5"/>
>   <text x="380" y="25" font-family="Arial, sans-serif" font-size="13" font-weight="bold" text-anchor="middle" fill="currentColor">SƠ ĐỒ KHỐI HỆ THỐNG TDM 12 KÊNH THOẠI (fₛ = 8 kHz)</text>
>   <text x="170" y="45" font-family="Arial, sans-serif" font-size="11" font-weight="bold" text-anchor="middle" fill="currentColor">PHÍA PHÁT (TRANSMITTER)</text>
>   <text x="590" y="45" font-family="Arial, sans-serif" font-size="11" font-weight="bold" text-anchor="middle" fill="currentColor">PHÍA THU (RECEIVER)</text>
>   <text x="15" y="75" font-family="Arial, sans-serif" font-size="11" fill="currentColor">g₁(t)</text>
>   <line x1="42" y1="71" x2="68" y2="71" stroke="currentColor" stroke-width="1.2" marker-end="url(#arrow2)"/>
>   <rect x="70" y="58" width="66" height="26" rx="4" fill="none" stroke="currentColor" stroke-width="1.2"/>
>   <text x="103" y="75" font-family="Arial, sans-serif" font-size="9.5" text-anchor="middle" fill="currentColor">Anti-alias LPF</text>
>   <line x1="136" y1="71" x2="178" y2="71" stroke="currentColor" stroke-width="1.2"/>
>   <circle cx="181" cy="71" r="3" fill="currentColor"/>
>   <text x="15" y="125" font-family="Arial, sans-serif" font-size="11" fill="currentColor">g₂(t)</text>
>   <line x1="42" y1="121" x2="68" y2="121" stroke="currentColor" stroke-width="1.2" marker-end="url(#arrow2)"/>
>   <rect x="70" y="108" width="66" height="26" rx="4" fill="none" stroke="currentColor" stroke-width="1.2"/>
>   <text x="103" y="125" font-family="Arial, sans-serif" font-size="9.5" text-anchor="middle" fill="currentColor">Anti-alias LPF</text>
>   <line x1="136" y1="121" x2="178" y2="121" stroke="currentColor" stroke-width="1.2"/>
>   <circle cx="181" cy="121" r="3" fill="currentColor"/>
>   <text x="103" y="162" font-family="Arial, sans-serif" font-size="14" font-weight="bold" text-anchor="middle" fill="currentColor">⋮</text>
>   <text x="12" y="195" font-family="Arial, sans-serif" font-size="11" fill="currentColor">g₁₂(t)</text>
>   <line x1="42" y1="191" x2="68" y2="191" stroke="currentColor" stroke-width="1.2" marker-end="url(#arrow2)"/>
>   <rect x="70" y="178" width="66" height="26" rx="4" fill="none" stroke="currentColor" stroke-width="1.2"/>
>   <text x="103" y="195" font-family="Arial, sans-serif" font-size="9.5" text-anchor="middle" fill="currentColor">Anti-alias LPF</text>
>   <line x1="136" y1="191" x2="178" y2="191" stroke="currentColor" stroke-width="1.2"/>
>   <circle cx="181" cy="191" r="3" fill="currentColor"/>
>   <rect x="168" y="52" width="76" height="158" rx="6" fill="none" stroke="currentColor" stroke-width="1.3" stroke-dasharray="4,3"/>
>   <circle cx="228" cy="131" r="4" fill="currentColor"/>
>   <line x1="228" y1="131" x2="184" y2="74" stroke="currentColor" stroke-width="2"/>
>   <text x="206" y="223" font-family="Arial, sans-serif" font-size="9.5" font-weight="bold" text-anchor="middle" fill="currentColor">Commutator</text>
>   <text x="206" y="235" font-family="Arial, sans-serif" font-size="8.5" text-anchor="middle" fill="currentColor">(96 k mẫu/s)</text>
>   <rect x="260" y="114" width="66" height="34" rx="4" fill="none" stroke="currentColor" stroke-width="1.2"/>
>   <text x="293" y="129" font-family="Arial, sans-serif" font-size="9.5" font-weight="bold" text-anchor="middle" fill="currentColor">Điều chế</text>
>   <text x="293" y="141" font-family="Arial, sans-serif" font-size="8.5" text-anchor="middle" fill="currentColor">PAM/PPM/PCM</text>
>   <line x1="232" y1="131" x2="258" y2="131" stroke="currentColor" stroke-width="1.2" marker-end="url(#arrow2)"/>
>   <line x1="326" y1="131" x2="346" y2="131" stroke="currentColor" stroke-width="1.5" marker-end="url(#arrow2)"/>
>   <rect x="348" y="114" width="64" height="34" rx="5" fill="none" stroke="currentColor" stroke-width="1.5"/>
>   <text x="380" y="129" font-family="Arial, sans-serif" font-size="10" font-weight="bold" text-anchor="middle" fill="currentColor">Kênh TDM</text>
>   <text x="380" y="141" font-family="Arial, sans-serif" font-size="8.5" text-anchor="middle" fill="currentColor">(Chung)</text>
>   <line x1="412" y1="131" x2="432" y2="131" stroke="currentColor" stroke-width="1.5" marker-end="url(#arrow2)"/>
>   <rect x="434" y="114" width="66" height="34" rx="4" fill="none" stroke="currentColor" stroke-width="1.2"/>
>   <text x="467" y="129" font-family="Arial, sans-serif" font-size="9.5" font-weight="bold" text-anchor="middle" fill="currentColor">Giải ĐC</text>
>   <text x="467" y="141" font-family="Arial, sans-serif" font-size="8.5" text-anchor="middle" fill="currentColor">PAM/PPM/PCM</text>
>   <line x1="500" y1="131" x2="526" y2="131" stroke="currentColor" stroke-width="1.2"/>
>   <rect x="516" y="52" width="76" height="158" rx="6" fill="none" stroke="currentColor" stroke-width="1.3" stroke-dasharray="4,3"/>
>   <circle cx="530" cy="131" r="4" fill="currentColor"/>
>   <line x1="530" y1="131" x2="574" y2="74" stroke="currentColor" stroke-width="2"/>
>   <text x="554" y="223" font-family="Arial, sans-serif" font-size="9.5" font-weight="bold" text-anchor="middle" fill="currentColor">Decommutator</text>
>   <text x="554" y="235" font-family="Arial, sans-serif" font-size="8.5" text-anchor="middle" fill="currentColor">(Đồng bộ Clock)</text>
>   <circle cx="577" cy="71" r="3" fill="currentColor"/>
>   <line x1="580" y1="71" x2="612" y2="71" stroke="currentColor" stroke-width="1.2" marker-end="url(#arrow2)"/>
>   <rect x="614" y="58" width="76" height="26" rx="4" fill="none" stroke="currentColor" stroke-width="1.2"/>
>   <text x="652" y="75" font-family="Arial, sans-serif" font-size="9.5" text-anchor="middle" fill="currentColor">Reconst. LPF</text>
>   <line x1="690" y1="71" x2="714" y2="71" stroke="currentColor" stroke-width="1.2" marker-end="url(#arrow2)"/>
>   <text x="734" y="75" font-family="Arial, sans-serif" font-size="11" fill="currentColor">g₁(t)</text>
>   <circle cx="577" cy="121" r="3" fill="currentColor"/>
>   <line x1="580" y1="121" x2="612" y2="121" stroke="currentColor" stroke-width="1.2" marker-end="url(#arrow2)"/>
>   <rect x="614" y="108" width="76" height="26" rx="4" fill="none" stroke="currentColor" stroke-width="1.2"/>
>   <text x="652" y="125" font-family="Arial, sans-serif" font-size="9.5" text-anchor="middle" fill="currentColor">Reconst. LPF</text>
>   <line x1="690" y1="121" x2="714" y2="121" stroke="currentColor" stroke-width="1.2" marker-end="url(#arrow2)"/>
>   <text x="734" y="125" font-family="Arial, sans-serif" font-size="11" fill="currentColor">g₂(t)</text>
>   <text x="652" y="162" font-family="Arial, sans-serif" font-size="14" font-weight="bold" text-anchor="middle" fill="currentColor">⋮</text>
>   <circle cx="577" cy="191" r="3" fill="currentColor"/>
>   <line x1="580" y1="191" x2="612" y2="191" stroke="currentColor" stroke-width="1.2" marker-end="url(#arrow2)"/>
>   <rect x="614" y="178" width="76" height="26" rx="4" fill="none" stroke="currentColor" stroke-width="1.2"/>
>   <text x="652" y="195" font-family="Arial, sans-serif" font-size="9.5" text-anchor="middle" fill="currentColor">Reconst. LPF</text>
>   <line x1="690" y1="191" x2="714" y2="191" stroke="currentColor" stroke-width="1.2" marker-end="url(#arrow2)"/>
>   <text x="736" y="195" font-family="Arial, sans-serif" font-size="11" fill="currentColor">g₁₂(t)</text>
> </svg>

> **Question #3: So sánh cách truyền thông tin TDM qua PAM, PPM và PCM**
>
> Trong hệ thống TDM, thông tin của từng kênh nhánh được truyền đi như thế nào khi sử dụng các phương pháp điều chế: (i) PAM; (ii) PPM; (iii) PCM?

> **Answer #3: So sánh cách truyền thông tin TDM qua PAM, PPM và PCM**
>
> | Phương pháp | Bản chất tín hiệu | Cách thức biểu diễn thông tin trong mỗi khe thời gian ($T_{\text{slot}}$) |
> |---|---|---|
> | **(i) PAM** *(Pulse Amplitude Modulation)* | Tương tự (rời rạc thời gian, liên tục biên độ) | Truyền một xung chữ nhật hẹp có **biên độ tỷ lệ thuận** với giá trị mẫu tức thời của kênh tương ứng. |
> | **(ii) PPM** *(Pulse Position Modulation)* | Tương tự (rời rạc thời gian, liên tục vị trí) | Truyền một xung có biên độ và độ rộng không đổi, nhưng **vị trí dịch chuyển thời gian** so với đầu khe tỷ lệ thuận với biên độ mẫu. |
> | **(iii) PCM** *(Pulse Code Modulation)* | Số hoàn toàn (rời rạc cả thời gian lẫn biên độ) | Mẫu được lượng tử hóa thành $M$ mức rồi mã hóa thành từ mã nhị phân $n = \log_2 M$ bit. Truyền nối tiếp **$n$ xung nhị phân** (mức $0$ và $1$) trong khe thời gian. |

> **Question #4: Tính băng thông hệ thống FDM và TDM-PPM (độ phân giải 2%)**
>
> Tính toán băng thông yêu cầu cho hệ thống FDM (12 kênh thoại $4\text{ kHz}$) và hệ thống TDM-PPM (12 kênh thoại $4\text{ kHz}$, độ phân giải PPM $2\%$). Giải thích công thức $B = \frac{1}{2\tau}$.

> **Answer #4: Tính băng thông hệ thống FDM và TDM-PPM (độ phân giải 2%)**
>
> **1. Băng thông hệ thống FDM (Theo sách Glover & Grant, Mục 5.4):**
> $$B_{\text{FDM}} = N \times B_{\text{kênh}} = 12 \times 4\text{ kHz} = 48\text{ kHz}$$
>
> **2. Băng thông hệ thống TDM-PPM:**
> - Tần số lấy mẫu Nyquist tối thiểu cho mỗi kênh thoại ($f_H = 4\text{ kHz}$):
>   $$f_s = 2f_H = 2 \times 4\text{ kHz} = 8\text{ kHz}$$
> - Tổng tốc độ xung (tốc độ khe thời gian) của $12$ kênh ghép xen kẽ:
>   $$R_{\text{pulse}} = N \times f_s = 12 \times 8\text{ kHz} = 96\text{ k xung/s} \implies T_{\text{slot}} = \frac{1}{96 \times 10^3}\text{ s}$$
> - Với độ phân giải vị trí $2\%$, khe thời gian chia thành $50$ vị trí rời rạc, độ rộng xung tối đa là:
>   $$\tau = 0.02 \times T_{\text{slot}} = \frac{0.02}{96 \times 10^3}\text{ s}$$
> - Áp dụng **Tiêu chuẩn băng thông Nyquist tối thiểu** (Mục 8.2 & 11.3.4) cho tốc độ ký hiệu tương đương $R_s = \frac{1}{\tau}$ (kênh thông thấp băng thông $B$ truyền tối đa $2B$ xung độc lập mỗi giây để không gây xuyên âm ISI):
>   $$B_{\text{TDM}} = \frac{R_s}{2} = \frac{1}{2\tau} = \frac{96 \times 10^3}{2 \times 0.02} = 2.4 \times 10^6\text{ Hz} = 2.4\text{ MHz}$$

---

### Bài 5.2: Tốc độ xung nhịp và tần số cắt bộ lọc trong TDM-PAM

#### Đề bài

Hai tín hiệu thông thấp ($M = 2$), mỗi tín hiệu giới hạn băng tần ở $f_H = 4\text{ kHz}$, được ghép kênh vào một kênh chung bằng điều chế biên độ xung (PAM). Mỗi tín hiệu được lấy mẫu xung lý tưởng (impulse sampled) với tốc độ $f_s = 10\text{ kHz}$. Dạng sóng tín hiệu ghép kênh theo thời gian được lọc qua một bộ lọc thông thấp lý tưởng (LPF) trước khi truyền đi:
* **(a)** Tìm tần số xung nhịp (tốc độ baud) tối thiểu của hệ thống.
* **(b)** Tìm tần số cắt tối thiểu của bộ lọc thông thấp (LPF).

> **Question #5: Tính tốc độ baud và tần số cắt LPF cho hệ thống TDM-PAM 2 kênh**
>
> Cho $M = 2$ tín hiệu băng gốc ($f_H = 4\text{ kHz}$) được lấy mẫu ở tốc độ $f_s = 10\text{ kHz}$ và ghép kênh TDM-PAM. Tính tần số xung nhịp (tốc độ baud) tối thiểu và tần số cắt tối thiểu của bộ lọc thông thấp (LPF) băng gốc trước khi truyền.

> **Answer #5: Tính tốc độ baud và tần số cắt LPF cho hệ thống TDM-PAM 2 kênh**
>
> **1. Tần số xung nhịp (tốc độ baud) tối thiểu:**
> - Bộ chuyển mạch lấy mẫu lần lượt $M = 2$ kênh, mỗi kênh ở tốc độ $f_s = 10\text{ kHz}$, nên tổng số mẫu (ký hiệu PAM) trên kênh chung mỗi giây là:
>   $$f_{\text{clock}} = R_{\text{baud}} = M \times f_s = 2 \times 10\text{ kHz} = 20\text{ kHz (hay 20 kbaud)}$$
>
> **2. Tần số cắt tối thiểu của bộ lọc thông thấp (LPF) (Theo sách Glover & Grant, Hình 5.13a):**
> - Để truyền chuỗi xung PAM ghép kênh tốc độ $M f_s = 20\text{ kbaud}$ mà các mẫu không giao thoa lẫn nhau tại các thời điểm lấy mẫu (điều kiện Nyquist cho truyền dẫn băng gốc), bộ lọc LPF phải có băng thông tối thiểu bằng một nửa tốc độ baud:
>   $$f_c = B_b = \frac{M \cdot f_s}{2} = \frac{20\text{ kHz}}{2} = 10\text{ kHz}$$


# Truyền thông số (Digital Communications)

## Chương 5: Lấy mẫu, Ghép kênh và Điều chế xung mã (Sampling, Multiplexing and PCM)

### Bài 5.7: Tính toán băng thông tối thiểu cho hệ thống TDM sử dụng PAM, PPM và PCM

#### Đề bài

Một hệ thống ghép kênh phân chia theo thời gian (TDM) kết hợp $N = 25$ tín hiệu đầu vào, mỗi tín hiệu có băng thông giới hạn $f_H = 3.3\text{ kHz}$ và được lấy mẫu với tần số $f_s = 8\text{ kHz}$[cite: 48]. Tính băng thông tối thiểu cần thiết để truyền tín hiệu ghép kênh này trong môi trường có nhiễu đối với từng phương pháp điều chế xung sau[cite: 48]:
- **(a)** Điều chế biên độ xung (PAM)[cite: 48].
- **(b)** Điều chế vị trí xung lượng tử hóa (Quantised PPM) với độ phân giải mức yêu cầu là $5\%$[cite: 48].
- **(c)** Điều chế xung mã nhị phân (Binary PCM) với độ phân giải mức yêu cầu $> 0.5\%$[cite: 48].

> **Question #1: Tốc độ lấy mẫu tổng và độ rộng khe thời gian của hệ thống TDM**
>
> Trong hệ thống TDM gồm $N = 25$ kênh, mỗi kênh lấy mẫu tại tần số $f_s = 8\text{ kHz}$, hãy tính tần số lấy mẫu tổng (tốc độ xung TDM) $f_{s,\text{TDM}}$ và khoảng thời gian dành cho mỗi khe kênh $T_{\text{slot}}$.

> **Answer #1: Tốc độ lấy mẫu tổng và độ rộng khe thời gian của hệ thống TDM**
>
> - **Tần số lấy mẫu tổng (tốc độ xung TDM):**
>   $$f_{s,\text{TDM}} = N \times f_s = 25 \times 8\text{ kHz} = 200\text{ kHz} \quad (\text{hay } 200.000\text{ mẫu/giây})$$
> - **Khoảng thời gian của một khe kênh:**
>   $$T_{\text{slot}} = \frac{1}{f_{s,\text{TDM}}} = \frac{1}{200 \times 10^3} = 5\text{ }\mu\text{s}$$

> **Question #2: Băng thông tối thiểu cho hệ thống TDM-PAM (Câu a)**
>
> Tính băng thông băng tần gốc tối thiểu $B_{\min,\text{PAM}}$ để truyền tín hiệu ghép kênh $25$ kênh bằng phương pháp điều chế biên độ xung (PAM) mà không gây nhiễu xuyên ký tự (ISI).

> **Answer #2: Băng thông tối thiểu cho hệ thống TDM-PAM (Câu a)**
>
> Theo tiêu chuẩn Nyquist, để truyền chuỗi xung PAM có tốc độ $f_{s,\text{TDM}} = 200\text{ kHz}$ qua kênh băng tần gốc mà không gây ISI, băng thông tối thiểu bằng một nửa tốc độ xung:
> $$B_{\min,\text{PAM}} = \frac{f_{s,\text{TDM}}}{2} = \frac{200\text{ kHz}}{2} = 100\text{ kHz}$$

> **Question #3: Băng thông tối thiểu cho hệ thống TDM-PPM lượng tử hóa (Câu b)**
>
> Tính băng thông tối thiểu $B_{\min,\text{PPM}}$ khi sử dụng điều chế vị trí xung lượng tử hóa (Quantised PPM) với độ phân giải mức yêu cầu là $5\%$.

> **Answer #3: Băng thông tối thiểu cho hệ thống TDM-PPM lượng tử hóa (Câu b)**
>
> - **Số mức lượng tử hóa vị trí trong mỗi khe thời gian:**
>   Với độ phân giải mức $5\% = 0.05$, số mức phân biệt được trong mỗi khe $T_{\text{slot}}$ là:
>   $$M = \frac{1}{0.05} = 20\text{ mức}$$
> - **Độ rộng xung PPM tối đa ($\tau$):**
>   $$\tau = \frac{T_{\text{slot}}}{M} = \frac{5\text{ }\mu\text{s}}{20} = 0.25\text{ }\mu\text{s}$$
> - **Băng thông tối thiểu cần thiết:**
>   $$B_{\min,\text{PPM}} = \frac{1}{2\tau} = \frac{1}{2 \times 0.25 \times 10^{-6}} = 2\text{ MHz}$$

> **Question #4: Băng thông tối thiểu cho hệ thống TDM-PCM nhị phân (Câu c)**
>
> Tính băng thông băng tần gốc tối thiểu $B_{\min,\text{PCM}}$ khi sử dụng điều chế xung mã nhị phân (Binary PCM) với độ phân giải mức yêu cầu tốt hơn $0.5\%$ ($> 0.5\%$).

> **Answer #4: Băng thông tối thiểu cho hệ thống TDM-PCM nhị phân (Câu c)**
>
> - **Số mức lượng tử ($M$) và số bit trên mỗi mẫu ($n$):**
>   Độ phân giải tốt hơn $0.5\%$ yêu cầu số mức lượng tử thỏa mãn:
>   $$M > \frac{1}{0.005} = 200\text{ mức}$$
>   Chọn $n$ nguyên nhỏ nhất sao cho $M = 2^n > 200 \implies 2^8 = 256 > 200 \implies n = 8\text{ bit/mẫu}$.
> - **Tốc độ bit tổng của hệ thống TDM-PCM:**
>   $$R_b = n \times f_{s,\text{TDM}} = 8 \times 200\text{ kHz} = 1600\text{ kbit/s} \quad (\text{hay } 1.6\text{ Mbit/s})$$
> - **Băng thông Nyquist tối thiểu:**
>   $$B_{\min,\text{PCM}} = \frac{R_b}{2} = \frac{1600\text{ kbit/s}}{2} = 800\text{ kHz}$$

### Bài 5.8: Tính số bit mã hóa, tốc độ bit và băng thông cho hệ thống PCM tuyến tính

#### Đề bài

Một tín hiệu nhạc hi-fi có băng thông $f_H = 20\text{ kHz}$ được truyền dưới dạng tín hiệu PCM lượng tử hóa tuyến tính, duy trì tỷ số tín hiệu trên nhiễu lượng tử $\text{SNqR} = 55\text{ dB}$[cite: 48]. Giả sử tỷ số công suất đỉnh trên công suất trung bình của tín hiệu (hệ số đỉnh) là $\alpha = 20\text{ dB}$[cite: 48]. Sử dụng công thức $\text{SNqR} = 4.8 + 6n - \alpha\text{ (dB)}$ để tính tốc độ bit PCM ($R_b$) và băng thông băng tần gốc tối thiểu ($B_{\min}$) cần thiết[cite: 48].

> **Question #5: Xác định số bit mã hóa trên mỗi mẫu ($n$) từ công thức SNqR**
>
> Từ yêu cầu $\text{SNqR} = 55\text{ dB}$ và hệ số đỉnh $\alpha = 20\text{ dB}$, hãy tính số bit mã hóa trên mỗi mẫu $n$ bằng công thức $\text{SNqR} = 4.8 + 6n - \alpha\text{ (dB)}$.

> **Answer #5: Xác định số bit mã hóa trên mỗi mẫu ($n$) từ công thức SNqR**
>
> Thay các giá trị đã cho vào công thức:
> $$\text{SNqR} = 4.8 + 6n - \alpha \quad (\text{dB})$$
> $$55 = 4.8 + 6n - 20$$
> $$6n = 55 + 20 - 4.8 = 70.2$$
> $$n = \frac{70.2}{6} = 11.7$$
>
> Vì $n$ phải là số nguyên và cần đảm bảo $\text{SNqR} \ge 55\text{ dB}$, ta làm tròn lên:
> $$n = 12\text{ bit/mẫu}$$

> **Question #6: Tính tốc độ bit PCM ($R_b$) và băng thông băng tần gốc tối thiểu ($B_{\min}$)**
>
> Với băng thông tín hiệu $f_H = 20\text{ kHz}$ và số bit mã hóa $n = 12\text{ bit/mẫu}$, hãy tính tốc độ bit $R_b$ và băng thông băng tần gốc tối thiểu $B_{\min}$ của hệ thống PCM.

> **Answer #6: Tính tốc độ bit PCM ($R_b$) và băng thông băng tần gốc tối thiểu ($B_{\min}$)**
>
> - **Tần số lấy mẫu tối thiểu theo tiêu chuẩn Nyquist:**
>   $$f_s = 2 f_H = 2 \times 20\text{ kHz} = 40\text{ kHz} \quad (\text{hay } 40.000\text{ mẫu/giây})$$
> - **Tốc độ bit PCM ($R_b$):**
>   $$R_b = n \times f_s = 12\text{ bit/mẫu} \times 40\text{ kHz} = 480\text{ kbit/s}$$
> - **Băng thông băng tần gốc tối thiểu ($B_{\min}$):**
>   $$B_{\min} = \frac{R_b}{2} = \frac{480\text{ kbit/s}}{2} = 240\text{ kHz}$$

### Bài 5.4: Lấy mẫu tín hiệu thông dải (Bandpass Sampling) và độ ổn định tần số bộ dao động

#### Đề bài

Một tín hiệu tương tự thông dải (bandpass signal) có băng thông $B = 40\text{ kHz}$ và tần số trung tâm $f_c = 10\text{ MHz}$[cite: 43]. Hãy xác định:
1. Tốc độ lấy mẫu lý thuyết tối thiểu ($f_{s,\min}$) để tránh hiện tượng chồng phổ (aliasing)[cite: 43].
2. Lựa chọn thực tế tốt nhất cho tần số lấy mẫu danh định ($f_s$)[cite: 43].
3. Một bộ dao động có độ ổn định tần số là $1$ phần triệu ($1\text{ ppm} = 10^{-6}$) có đủ đáp ứng để làm xung nhịp lấy mẫu hay không[cite: 43]?

> **Question #1: Xác định biên tần số của tín hiệu thông dải**
>
> Từ tần số trung tâm $f_c = 10\text{ MHz}$ và băng thông $B = 40\text{ kHz}$, hãy tính tần số biên dưới ($f_L$) và tần số biên trên ($f_H$) của tín hiệu thông dải.

> **Answer #1: Xác định biên tần số của tín hiệu thông dải**
>
> - **Tần số biên dưới ($f_L$):**
>   $$f_L = f_c - \frac{B}{2} = 10.000\text{ kHz} - 20\text{ kHz} = 9980\text{ kHz} \quad (9.98\text{ MHz})$$
> - **Tần số biên trên ($f_H$):**
>   $$f_H = f_c + \frac{B}{2} = 10.000\text{ kHz} + 20\text{ kHz} = 10.020\text{ kHz} \quad (10.02\text{ MHz})$$

> **Question #2: Tốc độ lấy mẫu lý thuyết tối thiểu ($f_{s,\min}$) để tránh aliasing**
>
> Áp dụng định lý lấy mẫu thông dải, hãy tính tốc độ lấy mẫu lý thuyết tối thiểu $f_{s,\min}$ để tránh chồng phổ cho tín hiệu có $f_H = 10.020\text{ kHz}$ và băng thông $B = 40\text{ kHz}$.

> **Answer #2: Tốc độ lấy mẫu lý thuyết tối thiểu ($f_{s,\min}$) để tránh aliasing**
>
> Theo định lý lấy mẫu tín hiệu thông dải, tần số lấy mẫu tối thiểu được tính bằng công thức:
> $$f_{s,\min} = \frac{2 f_H}{k}$$
> Trong đó $k$ là số nguyên lớn nhất không vượt quá $\frac{f_H}{B}$:
> $$k = \left\lfloor \frac{f_H}{B} \right\rfloor = \left\lfloor \frac{10.020\text{ kHz}}{40\text{ kHz}} \right\rfloor = \lfloor 250.5 \rfloor = 250$$
>
> Thay $k = 250$ vào công thức tính $f_{s,\min}$:
> $$f_{s,\min} = \frac{2 \times 10.020\text{ kHz}}{250} = 80.16\text{ kHz}$$

> **Question #3: Lựa chọn thực tế tốt nhất cho tần số lấy mẫu danh định ($f_s$)**
>
> Trong khoảng tần số lấy mẫu cho phép ứng với $k = 250$, đâu là lựa chọn tần số lấy mẫu danh định $f_s$ tốt nhất trong thực tế?

> **Answer #3: Lựa chọn thực tế tốt nhất cho tần số lấy mẫu danh định ($f_s$)**
>
> Ứng với $k = 250$, vùng tần số lấy mẫu hợp lệ không gây chồng phổ nằm trong khoảng:
> $$\frac{2 f_H}{k} \le f_s \le \frac{2 f_L}{k - 1}$$
> - **Giới hạn dưới:**
>   $$f_{s,\text{lower}} = \frac{2 \times 10.020\text{ kHz}}{250} = 80.1600\text{ kHz}$$
> - **Giới hạn trên:**
>   $$f_{s,\text{upper}} = \frac{2 \times 9980\text{ kHz}}{249} \approx 80.1606\text{ kHz}$$
>
> Để có khoảng dự phòng an toàn (guard band) đối xứng lớn nhất ở cả hai phía biên phổ nhằm chống lại sự trôi tần số và đặc tính dốc hữu hạn của bộ lọc tái tạo, lựa chọn thực tế tốt nhất là giá trị nằm chính giữa khoảng hợp lệ:
> $$f_{s,\text{nominal}} = \frac{80.1600 + 80.1606}{2} = 80.1603\text{ kHz}$$

> **Question #4: Đánh giá độ ổn định tần số của bộ dao động ($1\text{ ppm}$)**
>
> Kiểm tra xem một bộ dao động có độ ổn định tần số là $1\text{ ppm}$ ($10^{-6}$) có đủ chính xác để làm xung nhịp lấy mẫu tại $f_s = 80.1603\text{ kHz}$ mà không gây chồng phổ hay không.

> **Answer #4: Đánh giá độ ổn định tần số của bộ dao động ($1\text{ ppm}$)**
>
> - **Khoảng dự phòng cho phép ở mỗi phía tính từ tần số danh định:**
>   $$\Delta f_{\text{allowed}} = \pm \frac{80.1606 - 80.1600}{2} = \pm 0.0003\text{ kHz} = \pm 0.3\text{ Hz}$$
> - **Độ trôi tần số thực tế của bộ dao động ($1\text{ ppm}$):**
>   $$\Delta f_{\text{osc}} = \pm 10^{-6} \times 80.1603\text{ kHz} \approx \pm 0.08016\text{ Hz}$$
> - **Kết luận:**
>   Vì $|\Delta f_{\text{osc}}| \approx 0.08016\text{ Hz} < 0.3\text{ Hz}$ (tương đương độ ổn định yêu cầu tối đa là $\frac{0.3}{80.1603 \times 10^3} \approx 3.74\text{ ppm}$), nên bộ dao động có độ ổn định $1\text{ ppm}$ **hoàn toàn đáp ứng đủ** yêu cầu làm xung nhịp lấy mẫu (với điều kiện bộ lọc tái tạo có sườn dốc rất lý tưởng).