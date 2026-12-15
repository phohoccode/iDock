import type { Dictionary } from './types';

export const vi: Dictionary = {
  locale: 'vi',
  htmlLang: 'vi',
  meta: {
    title: 'iDock — Dùng iPhone ngay trên máy tính Windows',
    description:
      'Ứng dụng Windows miễn phí, mã nguồn mở giúp xem màn hình, điều khiển iPhone bằng chuột phím, nghe loa PC và truyền ảnh gốc, tệp tin qua USB/Wi-Fi.',
    ogTitle: 'iDock — iPhone của bạn. Ngay trên Windows.',
    ogDescription:
      'Hiển thị màn hình, điều khiển iPhone bằng chuột và bàn phím, nghe âm thanh trên Windows, xuất ảnh gốc và trao đổi tệp hai chiều qua USB hoặc Wi-Fi. Miễn phí, mã nguồn mở, hoạt động cục bộ.',
    keywords:
      'iDock, điều khiển iPhone trên Windows, chiếu màn hình iPhone lên máy tính, truyền ảnh iPhone sang Windows, kéo thả tệp iPhone, âm thanh iPhone ra PC, AirPlay Windows, USB Wi-Fi',
  },
  nav: {
    features: 'Tính năng',
    modes: 'Giao diện',
    useCases: 'Ứng dụng',
    gettingStarted: 'Cài đặt',
    faq: 'Hỏi đáp',
    download: 'Tải về',
    downloadCta: 'Tải về',
    githubAria: 'Mở trang GitHub của iDock',
    themeToggleAria: 'Chuyển giao diện Sáng và Tối',
    langSwitchLabel: 'EN',
    langSwitchAria: 'Chuyển sang Tiếng Anh',
    menuAria: 'Mở menu điều hướng',
    navAria: 'Điều hướng chính',
  },
  hero: {
    badge: 'Miễn phí · Mã nguồn mở · Windows 10 & 11 (64-bit)',
    titleLine1: 'iPhone của bạn.',
    titleLine2: 'Ngay trên Windows.',
    subtitle:
      'Hiển thị màn hình sắc nét, điều khiển iPhone bằng chuột và bàn phím, nghe âm thanh máy tính, lưu ảnh gốc và kéo thả tệp hai chiều — qua USB hoặc Wi-Fi, không cần jailbreak.',
    primaryCta: 'Tải iDock cho Windows',
    secondaryCta: 'Xem iDock hoạt động',
    tertiaryCta: 'Mã nguồn trên GitHub',
    laptopCaption: 'Bảng điều khiển iDock và cửa sổ iPhone nổi chạy song song ngay trên máy tính Windows',
    simNotice: 'Mô phỏng tương tác — không kết nối hay truy cập iPhone thật của bạn',
    simResetBtn: 'Đặt lại mô phỏng',
    stats: [
      { value: '60 FPS', label: 'Chiếu mượt & xoay ngang 90°' },
      { value: 'Âm thanh PC', label: 'Tích hợp sẵn trên loa Windows' },
      { value: 'Ảnh & Tệp', label: 'Xuất ảnh gốc & Thư mục iDock' },
      { value: '100% Cục bộ', label: 'Mã nguồn mở, không cần jailbreak' },
    ],
  },
  features: {
    eyebrow: 'Bạn có thể làm gì với iDock?',
    title: 'Mọi thao tác cần thiết với iPhone, gọn gàng trên Windows.',
    subtitle:
      'Từ xem màn hình nhanh qua AirPlay đến điều khiển trọn vẹn bằng chuột phím, nghe âm thanh và chuyển ảnh, tệp tin — rõ ràng phạm vi hỗ trợ theo từng chế độ.',
    tryBtn: 'Thử trên mô phỏng',
    viewScreenBtn: 'Xem ảnh thực tế',
    items: [
      {
        preset: 'display',
        num: '01',
        eyebrow: 'Hiển thị màn hình',
        title: 'Mọi thứ trên iPhone, ngay trước mắt bạn',
        body: 'Xem màn hình iPhone rõ chữ, màu đen sâu đúng tỷ lệ thiết bị, xoay ngang 90° và ghim nổi trên các cửa sổ làm việc khác. Tự thích nghi theo chất lượng mạng để hạn chế đứng hình.',
        benefitTag: 'Rõ nét · Xoay 90° · Ghim nổi',
        scopeNote: 'Hỗ trợ USB, Wi-Fi & AirPlay (Chỉ xem)',
      },
      {
        preset: 'input',
        num: '02',
        eyebrow: 'Điều khiển & Gõ tiếng Việt',
        title: 'Điều khiển iPhone mà không rời tay khỏi bàn phím',
        body: 'Bấm, vuốt, cuộn, thu phóng hai ngón và bấm nút cứng bên hông ngay trên Windows. Hỗ trợ gõ đủ tiếng Việt có dấu (VNI/Telex, tương thích UniKey/EVKey) và sao chép dán văn bản Ctrl+C/V hai chiều.',
        benefitTag: 'Chuột & Phím · Tiếng Việt · Ctrl+C/V',
        scopeNote: 'Chế độ Điều khiển đầy đủ (iOS 17+ & Chế độ nhà phát triển)',
      },
      {
        preset: 'audio',
        num: '03',
        eyebrow: 'Âm thanh trên Windows',
        title: 'Không chỉ nhìn thấy. Bạn còn có thể nghe thấy.',
        body: 'Phát âm thanh iPhone thẳng ra loa hoặc tai nghe Windows mà không cần cài thêm tiện ích ngoài. Ở chế độ Điều khiển đầy đủ, loa iPhone tự giảm âm tránh vọng tiếng và tự nối lại khi bạn đổi tai nghe.',
        benefitTag: 'Tích hợp sẵn · Tự giảm loa iPhone',
        scopeNote: 'Hỗ trợ Điều khiển đầy đủ & AirPlay (tùy ổn định Wi-Fi/DRM)',
      },
      {
        galleryIndex: 1,
        num: '04',
        eyebrow: 'Ảnh & Video gốc',
        title: 'Lưu ảnh và video nguyên bản về Windows',
        body: 'Duyệt thư viện ảnh iPhone theo lưới 4 cột hoặc danh sách, xem trước trực tiếp và bấm “Sao lưu ảnh mới” để xuất ảnh/video gốc không nén (.HEIC, .JPG, .MOV, .MP4) — không cần gửi qua ứng dụng chat.',
        benefitTag: 'Lưới ảnh 4 cột · Xuất gốc 100%',
        scopeNote: 'Xuất từ thư viện ảnh iPhone · USB không cần Chế độ nhà phát triển',
      },
      {
        galleryIndex: 2,
        num: '05',
        eyebrow: 'Trao đổi tệp hai chiều',
        title: 'Kéo thả tệp giữa Windows và Thư mục iDock',
        body: 'Kéo thả tệp hoặc cả thư mục từ Windows vào cửa sổ iDock để mở xem ngay trong ứng dụng Tệp (Files) trên iPhone, tạo thư mục con hoặc tải tệp ngược về máy tính qua USB và Wi-Fi.',
        benefitTag: 'Kéo thả hai chiều · Thư mục iDock',
        scopeNote: 'Hoạt động trong Thư mục iDock & app hỗ trợ chia sẻ tệp (không truy cập hệ thống gốc iOS)',
      },
      {
        preset: 'handoff',
        num: '06',
        eyebrow: 'Kết nối USB & Wi-Fi',
        title: 'Chọn cáp ổn định hoặc Wi-Fi gọn gàng',
        body: 'Cắm cáp USB cho chất lượng sắc nét nhất và sao lưu tốc độ cao, hoặc ghép đôi một lần để rút cáp dùng không dây. iDock tự chuyển mượt giữa USB và Wi-Fi mà không tắt cửa sổ đang mở.',
        benefitTag: 'USB · Wi-Fi · Chuyển mượt không tắt cửa sổ',
        scopeNote: 'Wi-Fi cần ghép đôi qua cáp 1 lần và chung mạng nội bộ',
      },
    ],
    connectivity: {
      eyebrow: 'Chọn cách kết nối phù hợp',
      title: 'USB, Wi-Fi hay AirPlay — chế độ nào hợp với bạn?',
      subtitle:
        'Mỗi phương thức phù hợp một nhu cầu khác nhau. Bạn có thể chuyển đổi linh hoạt bất cứ lúc nào ngay trong Bảng điều khiển.',
      compareLinkText: 'Xem bảng so sánh đầy đủ 4 chế độ',
      methods: [
        {
          id: 'usb',
          badge: 'Ổn định nhất · Tốc độ cao',
          title: 'Cáp USB trực tiếp',
          bestFor: 'Phù hợp làm việc liên tục, xem hình sắc nét nhất và sao lưu nhiều ảnh/video gốc.',
          capabilities: 'Chiếu màn hình + Điều khiển chuột/phím + Gõ tiếng Việt + Clipboard + Âm thanh PC + Ảnh & Tệp hai chiều.',
          requirement: 'Cần ứng dụng Apple Devices (miễn phí). Bật Chế độ nhà phát triển nếu điều khiển; chỉ chép ảnh/tệp qua USB thì không cần bật.',
        },
        {
          id: 'wifi',
          badge: 'Linh hoạt không dây',
          title: 'Wi-Fi (Điều khiển đầy đủ)',
          bestFor: 'Phù hợp bàn làm việc gọn không dây sau một lần ghép đôi qua cáp USB.',
          capabilities: 'Đầy đủ chiếu màn hình, điều khiển, âm thanh PC, sao lưu ảnh và kéo thả tệp hai chiều; tự chuyển qua lại với USB.',
          requirement: 'Cần ghép đôi USB 1 lần, chung mạng Wi-Fi nội bộ và bật Chế độ nhà phát triển (iOS 17+). Độ ổn định tùy tín hiệu Wi-Fi.',
        },
        {
          id: 'airplay',
          badge: 'Nhanh trong 10 giây',
          title: 'AirPlay — Chỉ xem',
          bestFor: 'Phù hợp trình chiếu nhanh màn hình và âm thanh mà không muốn cắm cáp hay cài đặt trên iPhone.',
          capabilities: 'Chiếu màn hình + phát âm thanh iPhone ra loa Windows qua Trung tâm điều khiển.',
          requirement: 'Chỉ cần chung mạng Wi-Fi (iOS 17+). Không cần cáp USB hay Chế độ nhà phát triển; không hỗ trợ điều khiển chuột phím hoặc truyền tệp.',
        },
      ],
    },
  },
  useCases: {
    eyebrow: 'Tình huống sử dụng thực tế',
    title: 'Hữu ích trong đúng công việc bạn làm mỗi ngày.',
    subtitle:
      'Không cần thay đổi thói quen dùng iPhone hay Windows — iDock giúp hai thiết bị phối hợp tự nhiên trên cùng một màn hình.',
    items: [
      {
        num: '01',
        category: 'Làm việc & Học tập',
        title: 'Trả lời tin nhắn, xem mã OTP ngay cạnh tài liệu',
        problem: 'Đang gõ báo cáo trên Windows nhưng liên tục phải cầm điện thoại để đọc thông báo, nhập OTP hoặc trả lời tin nhắn dài.',
        solution: 'Ghim cửa sổ iPhone nổi ngay góc màn hình, gõ tiếng Việt nhanh bằng bàn phím máy tính và sao chép dán đường link, đoạn văn qua lại bằng Ctrl+C/V.',
      },
      {
        num: '02',
        category: 'Quản lý ảnh & tệp',
        title: 'Xuất ảnh gốc không nén và gửi tài liệu hai chiều',
        problem: 'Gửi ảnh qua ứng dụng chat bị giảm chất lượng, còn tải qua đám mây thì chậm và tốn dung lượng lưu trữ.',
        solution: 'Mở tab Tệp tin để xem lưới ảnh 4 cột, bấm “Sao lưu ảnh mới” xuất nguyên bản về Windows, hoặc kéo thả file PDF/Word vào Thư mục iDock để mở ngay trên iPhone.',
      },
      {
        num: '03',
        category: 'Trình diễn & Hướng dẫn',
        title: 'Chia sẻ màn hình iPhone rõ nét khi họp hoặc quay bài giảng',
        problem: 'Cần minh họa ứng dụng di động trong cuộc họp trực tuyến hoặc làm video hướng dẫn trên Windows nhưng hình chiếu hay bị mờ, lệch khung.',
        solution: 'Hiển thị cửa sổ iPhone đúng tỷ lệ, rõ chữ, có thể xoay ngang 90° để chia sẻ trong cuộc họp hoặc ghi lại bằng phần mềm quay màn hình trên PC.',
        note: 'iDock hỗ trợ chụp ảnh màn hình nhanh (Ctrl+Shift+S); để quay video màn hình, hãy dùng công cụ quay PC như OBS.',
      },
      {
        num: '04',
        category: 'Giải trí',
        title: 'Xem nội dung và nghe âm thanh iPhone trên màn hình lớn',
        problem: 'Muốn xem clip hoặc nghe nhạc từ ứng dụng trên iPhone qua tai nghe/loa đang gắn sẵn trên máy tính mà không phải đổi tai nghe.',
        solution: 'Bật âm thanh PC tích hợp sẵn ở chế độ Điều khiển đầy đủ hoặc AirPlay — âm thanh phát ra loa Windows đồng thời giảm loa iPhone để không bị vọng.',
        note: 'Một số ứng dụng phát phim có bảo vệ bản quyền (DRM) có thể tự chặn chiếu hình theo quy định của iOS.',
      },
      {
        num: '05',
        category: 'Lập trình & Kiểm thử',
        title: 'Thao tác thiết bị iOS thật và kiểm tra nhanh ngay trên Windows',
        problem: 'Kiểm thử giao diện và dòng chảy ứng dụng trên iPhone thật tốn thời gian chuyển tay liên tục và khó theo dõi trạng thái kết nối.',
        solution: 'Điều khiển thiết bị thật bằng chuột/bàn phím, bật bảng thông số trực tiếp (Ctrl+Shift+F) và chạy lệnh idock doctor --json để tự động kiểm tra môi trường.',
      },
    ],
  },
  performance: {
    eyebrow: 'Hiệu suất kiểm chứng & Quyền riêng tư',
    title: 'Nhẹ máy, có số liệu đo kiểm minh bạch và hoạt động hoàn toàn cục bộ.',
    subtitle:
      'Mọi con số dưới đây đều trích trực tiếp từ báo cáo đo thực tế trên phần cứng thật (iPhone 14 Pro & laptop Windows 11 Intel Core i5-11400H), kèm rõ điều kiện đo và phạm vi chưa kiểm thử.',
    kpis: [
      {
        value: '60',
        counterTarget: '60',
        unit: 'FPS',
        label: 'Hiển thị mượt chuẩn 60 hình/giây',
        detail: 'Đạt 60 FPS nguồn/giải mã khi nội dung chuyển động; độ trễ trình chiếu phần mềm 0,3–0,4 ms trên màn hình 144 Hz',
      },
      {
        value: '0',
        counterTarget: '0',
        unit: 'frame drop',
        label: 'Ổn định trong bài đo 5 phút',
        detail: '0 khung hình rơi và 0 lần ngắt âm thanh suốt 5 phút liên tục qua USB và Wi-Fi trên mạng nội bộ ổn định',
      },
      {
        value: '~158',
        counterTarget: '158',
        counterPrefix: '~',
        unit: 'MB RAM',
        label: 'Gọn nhẹ bộ nhớ',
        detail: 'Bộ nhớ làm việc ổn định ~158 MB (USB) và ~142–157 MB (Wi-Fi) trong bài đo 5 phút, không rò rỉ bộ nhớ',
      },
      {
        value: '1–3',
        unit: '% CPU',
        label: 'Ít chiếm tài nguyên máy',
        detail: '0,24–1,13% CPU khi đo nền 5 phút và ~2,2–2,6% CPU khi mở cửa sổ hiển thị 60 FPS trên Intel Core i5-11400H',
      },
    ],
    trustEyebrow: 'Quyền riêng tư, Bảo mật & Mã nguồn mở',
    pillars: [
      {
        badge: '100% Cục bộ',
        title: 'Dữ liệu đi thẳng giữa iPhone và Windows',
        description:
          'Hình ảnh, âm thanh, thao tác và tệp tin chỉ truyền trực tiếp qua cáp USB hoặc mạng Wi-Fi nội bộ — không tài khoản, không máy chủ trung gian và ứng dụng desktop không gửi dữ liệu theo dõi.',
      },
      {
        badge: 'Mã nguồn mở MIT / Apache-2.0',
        title: 'Minh bạch mã nguồn và tự kiểm tra tệp tải',
        description:
          'Toàn bộ mã nguồn công khai trên GitHub. Mỗi bản phát hành chính thức đều đính kèm mã kiểm tra SHA-256, danh mục thành phần phần mềm và tệp kê khai để bạn tự xác minh trước khi mở.',
      },
      {
        badge: 'Trung thực giới hạn',
        title: 'Công khai cả điều kiện đo lẫn phần chưa kiểm thử',
        description:
          'Hiệu suất thực tế phụ thuộc cấu hình máy và độ ổn định Wi-Fi. Chúng tôi dẫn link trực tiếp tới báo cáo gốc và ghi rõ độ trễ quang học đầu-cuối chưa có thiết bị đo chuyên dụng.',
      },
    ],
    detailsToggle: 'Xem chi tiết: cách hoạt động & bảng số liệu đo thực tế',
    detailsSubtitle:
      'Trích từ báo cáo kiểm chứng bản Release nhúng tĩnh bộ giải mã âm thanh trên iPhone 14 Pro và Windows 11 (Intel Core i5-11400H, đo ngày 13/12/2026).',
    pipelineTitle: '4 bước iDock đưa màn hình và âm thanh iPhone lên Windows',
    pipelineSteps: [
      {
        stage: '1. Truyền trực tiếp tại chỗ',
        tech: 'Cáp USB hoặc chung Wi-Fi',
        detail: 'Hình ảnh, âm thanh và tệp tin đi thẳng giữa iPhone và máy tính trong mạng nội bộ, không qua máy chủ đám mây.',
      },
      {
        stage: '2. Xử lý hình ảnh gọn nhẹ',
        tech: 'Tận dụng đồ họa sẵn có trên Windows',
        detail: 'Tự động dùng khả năng giải mã sẵn có của card đồ họa để chữ rõ nét và giữ mức dùng CPU thấp.',
      },
      {
        stage: '3. Tự thích nghi theo ngữ cảnh',
        tech: '60 FPS · Chuẩn màu nền tối sâu',
        detail: 'Tự cân chỉnh bộ đệm khi xem phim, chơi game hay gõ chữ và chủ động phục hồi nếu Wi-Fi gặp nhiễu.',
      },
      {
        stage: '4. Âm thanh đồng bộ & tự nối lại',
        tech: 'Bộ giải mã tích hợp sẵn',
        detail: 'Phát tiếng ra loa hoặc tai nghe Windows không cần cài thêm phần mềm ngoài, tự khôi phục khi đổi tai nghe.',
      },
    ],
    tableTitle: 'Bảng số liệu đo kiểm thực tế (iPhone 14 Pro · Windows 11 x64)',
    tableSubtitle:
      'Đo trên bản phát hành tối ưu (Release nhúng sẵn bộ giải mã âm thanh, không chạy tiến trình phụ bên ngoài), laptop Windows 11 Intel Core i5-11400H, Intel UHD Graphics.',
    tableHeaders: ['Bài đo (5 phút / 30 giây)', 'Hình ảnh & Giải mã', 'Khung hình rơi', 'CPU & Bộ nhớ', 'Âm thanh'],
    tableRows: [
      {
        scenario: 'Cáp USB · Hình độ phân giải cao + Âm thanh (đo nền 5 phút)',
        dxvaP95: '10.545 khung · Giải mã trung bình 8,97 ms (95% ≤ 12,74 ms)',
        drops: '0 rơi / 0 gián đoạn',
        resources: '0,24–1,13% CPU · ~158 MB RAM (+0,9 MB)',
        audioSync: '0 ngắt tiếng · Giải mã 0,05 ms',
      },
      {
        scenario: 'Không dây Wi-Fi · Hình + Âm thanh trên LAN ổn định (5 phút)',
        dxvaP95: '10.664 khung · Giải mã trung bình 8,38 ms (95% ≤ 9,87 ms)',
        drops: '0 rơi / 0 gián đoạn',
        resources: '0,26–1,07% CPU · RAM ổn định (+0,7 MB)',
        audioSync: '0 ngắt tiếng · Giải mã 0,07 ms',
      },
      {
        scenario: 'Cửa sổ hiển thị thực tế 60 FPS (USB, màn hình 144 Hz, 30 giây)',
        dxvaP95: '60,0 FPS nguồn · Hiển thị 0,3–0,4 ms · Giải mã 9,1 ms',
        drops: '0 rơi khung hình',
        resources: '~2,6% CPU khi hiển thị trực tiếp',
        audioSync: '0 ngắt tiếng · Lệch A/V +1,8 đến +21,3 ms',
      },
      {
        scenario: 'AirPlay Chỉ xem trên phần cứng thật (Wi-Fi)',
        dxvaP95: 'Nhận & giải mã hình H.264 trực tiếp qua Wi-Fi',
        drops: 'Đạt kiểm thử chức năng',
        resources: 'Không tiến trình phụ bên ngoài',
        audioSync: 'Phát trực tiếp ra loa Windows',
      },
    ],
    methodologyNote:
      'Phạm vi & giới hạn đã công bố: Các số liệu trên đo trên 1 cấu hình tham chiếu trong tối đa 5 phút (mạng LAN ổn định). Độ trễ quang học từ lúc chạm đến khi hình đổi (optical input-to-display) và thử nghiệm kéo dài nhiều giờ chưa được đo. Mức tiêu thụ thực tế thay đổi tùy phần cứng PC và chất lượng Wi-Fi. Nhấn Ctrl+Shift+F khi đang dùng để tự xem thông số trực tiếp.',
    limitationsNote:
      'Lưu ý minh bạch: Website tĩnh này không đặt cookie theo dõi hay công cụ quảng cáo; chỉ gọi dữ liệu công khai từ GitHub Releases để hiển thị phiên bản mới nhất.',
    methodologyLinkText: 'Đọc báo cáo benchmark đầy đủ (GitHub)',
    architectureLinkText: 'Xem tài liệu kiến trúc (GitHub)',
  },
  modes: {
    label: 'Giao diện thực tế iDock',
    eyebrow: 'Ảnh chụp thực tế & Lệnh nhanh',
    title: 'Xem giao diện thật trên Windows trước khi tải về.',
    subtitle:
      'Toàn bộ 6 ảnh chụp dưới đây lấy trực tiếp từ ứng dụng iDock thật trên Windows — hoặc chuyển sang tab Lệnh nhanh nếu bạn thích dùng PowerShell.',
    tabs: {
      gui: { label: 'Ứng dụng đồ họa' },
      cli: {
        label: 'Lệnh nhanh (PowerShell)',
        headline: 'Vài lệnh nhanh tiện lợi (không bắt buộc)',
        description:
          'Nếu bạn quen dùng dòng lệnh PowerShell, chỉ cần chọn thêm lệnh iDock khi cài đặt để kiểm tra máy, ghép Wi-Fi hoặc mở nhanh cửa sổ chiếu.',
        sourceBuildLink: 'Hướng dẫn build từ mã nguồn (GitHub)',
        previewLabel: 'Mô phỏng lệnh',
        runningLabel: 'Đang chạy mô phỏng…',
        progressLabel: 'Đang mô phỏng kiểm tra',
        copyBtn: 'Sao chép',
        copiedBtn: 'Đã chép',
        commands: [
          {
            id: 'version',
            command: 'idock --version | Out-Host',
            summary: 'Kiểm tra phiên bản iDock đang cài trên máy tính',
            output: [{ delayMs: 0, lines: ['idock {version}'] }],
          },
          {
            id: 'doctor',
            command: 'idock doctor',
            summary: 'Tự kiểm tra xem máy tính đã sẵn sàng kết nối iPhone chưa và gợi ý cách sửa',
            output: [
              { delayMs: 0, lines: ['Báo cáo kiểm tra sẵn sàng iDock (Windows)'] },
              { delayMs: 95, lines: ['[PASS] Ứng dụng Apple Devices trên Windows'] },
              { delayMs: 110, lines: ['[WARN] Kết nối USB: chưa thấy iPhone đang cắm cáp'] },
              { delayMs: 110, lines: ['[PASS] Mạng Wi-Fi nội bộ sẵn sàng'] },
              { delayMs: 130, lines: ['[WARN] Tường lửa Windows: nên cho phép tìm iPhone qua Wi-Fi'] },
              { delayMs: 145, lines: ['[PASS] Hình ảnh & âm thanh trên Windows sẵn sàng'] },
              { delayMs: 120, lines: ['', 'Tóm tắt: Máy tính đã sẵn sàng kết nối iPhone.'] },
            ],
          },
          {
            id: 'wifi-pair',
            command: 'idock wifi-pair',
            summary: 'Ghép đôi qua cáp USB một lần để lần sau điều khiển không dây qua Wi-Fi',
            output: [
              { delayMs: 0, lines: ['[INFO] Đang tìm iPhone cắm qua cáp USB…'] },
              { delayMs: 280, lines: ['[OK]   Đã nhận iPhone qua USB', '[INFO] Đang thiết lập kết nối Wi-Fi không dây…'] },
              { delayMs: 420, lines: ['[INFO] Mở khóa iPhone và bấm Cho phép nếu máy hỏi.'] },
              { delayMs: 380, lines: ['[OK]   Ghép đôi Wi-Fi thành công!'] },
              { delayMs: 280, lines: ['Giờ bạn có thể rút cáp và mở nhanh bằng lệnh:', '  idock connect --wifi'] },
            ],
          },
          {
            id: 'connect',
            command: 'idock connect --wifi',
            summary: 'Mở màn hình, điều khiển và nghe âm thanh iPhone không dây qua Wi-Fi',
            output: [
              { delayMs: 0, lines: ['[INFO] Đang tìm iPhone đã ghép đôi trên cùng mạng Wi-Fi…'] },
              { delayMs: 360, lines: ['[OK]   Đã tìm thấy iPhone', '[INFO] Đang mở hình ảnh, điều khiển và âm thanh PC…'] },
              { delayMs: 300, lines: ['[OK]   Kết nối Wi-Fi thành công!', '[INFO] Cửa sổ iPhone đã sẵn sàng (nhấn Ctrl+Shift+F để xem tốc độ).'] },
              { delayMs: 450, lines: ['[INFO] Đã đóng cửa sổ chiếu màn hình.'] },
            ],
          },
          {
            id: 'probe',
            command: 'idock probe-stream --seconds 10 --prod-audio',
            summary: 'Đo nhanh độ mượt hình ảnh và âm thanh trong 10 giây qua cáp USB',
            output: [
              { delayMs: 0, lines: ['[INFO] Đang kết nối iPhone qua cáp USB…'] },
              { delayMs: 280, lines: ['[INFO] Đang kiểm tra độ mượt và âm thanh trong 10 giây…'], progress: 25 },
              { delayMs: 395, lines: [], progress: 70 },
              { delayMs: 330, lines: [], progress: 100 },
              { delayMs: 230, lines: ['Kết quả minh họa (10 giây, USB):', '  Độ mượt hình ảnh : 60 hình/giây', '  Khung hình rơi   : 0', '  Âm thanh máy tính: Ổn định, không ngắt tiếng'] },
              { delayMs: 190, lines: ['[INFO] Cắm iPhone và chạy lệnh này để tự đo trên cấu hình máy của bạn.'] },
            ],
          },
          {
            id: 'demo',
            command: 'idock demo',
            summary: 'Mở cửa sổ giả lập để xem trước iDock ngay cả khi chưa cắm iPhone',
            output: [
              { delayMs: 0, lines: ['[INFO] Đang mở chế độ dùng thử iDock…'] },
              { delayMs: 320, lines: ['[OK]   Đã mở cửa sổ iPhone giả lập.'] },
              { delayMs: 410, lines: ['[INFO] Đã đóng cửa sổ dùng thử.'] },
            ],
          },
        ],
      },
    },
  },
  gettingStarted: {
    eyebrow: 'Tương thích & Bắt đầu nhanh',
    title: 'Kiểm tra thiết bị và bắt đầu chỉ trong vài phút.',
    subtitle:
      'Xem rõ máy tính và iPhone cần chuẩn bị gì trước khi tải — chọn AirPlay để xem ngay trong 10 giây, hoặc làm 3 bước ngắn để mở trọn vẹn điều khiển và truyền tệp.',
    requirementsTitle: 'Khả năng tương thích & Điều kiện cần thiết',
    compatibilityNote:
      'Lưu ý phân biệt: Bản chạy trực tiếp (idock.exe) có thể mở giao diện ngay trên Windows 10/11 64-bit, nhưng để dùng đủ tính năng USB/Điều khiển bạn cần Apple Devices và bật Chế độ nhà phát triển theo hướng dẫn bên dưới.',
    shortcutsTitle: 'Phím tắt tiện tay',
    shortcuts: [
      { keys: 'Click / Kéo chuột', action: 'Chạm & vuốt màn hình' },
      { keys: 'Ctrl + Cuộn', action: 'Thu phóng 2 ngón' },
      { keys: 'Click phải', action: 'Quay lại (Back)' },
      { keys: 'Ctrl + Shift + R', action: 'Xoay ngang 90°' },
      { keys: 'Ctrl + Shift + T', action: 'Ghim luôn trên cùng' },
      { keys: 'Ctrl + Shift + S', action: 'Chụp ảnh màn hình' },
      { keys: 'Ctrl + Shift + H', action: 'Về màn hình chính' },
      { keys: 'Ctrl + Shift + F', action: 'Xem thông số trực tiếp' },
      { keys: 'Kéo thả tệp', action: 'Gửi thẳng vào Thư mục iDock' },
    ],
  },
  faq: {
    eyebrow: 'Câu hỏi thường gặp',
    title: 'Giải đáp nhanh trước khi bạn tải về.',
    subtitle:
      'Những câu hỏi phổ biến nhất về chi phí, quyền riêng tư, Chế độ nhà phát triển và khả năng tương thích của iDock.',
    docsLinkText: 'Xem thêm tài liệu chi tiết trên GitHub',
    items: [
      {
        q: 'iDock có miễn phí hoàn toàn và có cần tạo tài khoản không?',
        a: 'Có. iDock miễn phí, mã nguồn mở theo giấy phép kép MIT / Apache-2.0, không quảng cáo và không yêu cầu đăng ký tài khoản.',
      },
      {
        q: 'Tôi có cần jailbreak iPhone hay cài thêm ứng dụng trên App Store không?',
        a: 'Không cần jailbreak. Với iOS 17 trở lên (Điều khiển đầy đủ, AirPlay và Truyền ảnh/tệp), bạn không phải cài thêm app nào lên iPhone. Riêng iPhone chạy iOS 15–16 mới cần ứng dụng hỗ trợ (Chế độ tương thích).',
      },
      {
        q: 'Chế độ nhà phát triển (Developer Mode) là gì và khi nào tôi KHÔNG cần bật?',
        a: 'Đây là công tắc bảo mật có sẵn của Apple trong Cài đặt → Quyền riêng tư & Bảo mật cho phép máy tính điều khiển màn hình iPhone (không cần tài khoản lập trình viên). Nếu mục này bị ẩn, cắm USB rồi bấm “Hiện mục bị ẩn” trong iDock. Bạn KHÔNG cần bật mục này nếu chỉ xem qua AirPlay hoặc chỉ truyền ảnh/tệp qua cáp USB.',
      },
      {
        q: 'USB, Wi-Fi và AirPlay khác nhau thế nào — tôi nên chọn cách nào?',
        a: 'Chọn cáp USB khi cần độ nét cao nhất, ổn định nhất và sao lưu nhiều ảnh. Chọn Wi-Fi (sau 1 lần ghép đôi USB) khi muốn điều khiển và truyền tệp không dây gọn gàng. Chọn AirPlay khi chỉ cần xem màn hình + nghe tiếng nhanh trong 10 giây mà không cần chuột phím hay cáp.',
      },
      {
        q: 'Điều khiển bằng chuột, bàn phím và gõ tiếng Việt hoạt động ở chế độ nào?',
        a: 'Hoạt động ở chế độ Điều khiển đầy đủ (iOS 17+) qua cả USB lẫn Wi-Fi — hỗ trợ click, vuốt, thu phóng 2 ngón, gõ tiếng Việt VNI/Telex (tương thích UniKey, EVKey, Windows IME) và sao chép dán văn bản Ctrl+C/V. Chế độ AirPlay chỉ để xem và nghe âm thanh.',
      },
      {
        q: 'Làm sao để nghe âm thanh iPhone trên loa hoặc tai nghe Windows?',
        a: 'Bản tải chính thức trên GitHub đã tích hợp sẵn bộ giải mã âm thanh bên trong nên âm thanh hoạt động ngay ở cả Điều khiển đầy đủ và AirPlay. Bạn có thể chọn đúng loa/tai nghe trong tab Cài đặt; ở chế độ Điều khiển đầy đủ, iDock tự giảm loa iPhone để tránh vọng tiếng.',
      },
      {
        q: 'Truyền ảnh và truyền tệp có truy cập được mọi thư mục trong iPhone không?',
        a: 'Không — để tuân thủ bảo mật của iOS, iDock tách rõ 2 phạm vi: (1) Thư viện ảnh & video gốc cho phép duyệt lưới 4 cột và xuất ảnh/video gốc về Windows; (2) Trao đổi tệp hai chiều hoạt động trong Thư mục iDock (xem trực tiếp trong app Tệp trên iPhone) và các ứng dụng hỗ trợ chia sẻ tệp.',
      },
      {
        q: 'Máy tính Windows của tôi cần cài thêm Apple Devices hay tiện ích video nào không?',
        a: 'Để kết nối cáp USB và truyền tệp ổn định, hãy cài ứng dụng Apple Devices miễn phí chính chủ từ Microsoft Store (hoặc iTunes). Hầu hết máy Windows 11 đã có sẵn bộ giải mã video HEVC; nếu khung chiếu bị đen trên Windows 10 hoặc Windows N, hãy cài HEVC Video Extensions hoặc Media Feature Pack từ Microsoft Store.',
      },
      {
        q: 'Màn hình, âm thanh và ảnh cá nhân của tôi có bị gửi lên máy chủ bên ngoài không?',
        a: 'Không. Ứng dụng iDock trên Windows truyền dữ liệu trực tiếp giữa iPhone và máy tính của bạn qua cáp USB hoặc Wi-Fi nội bộ, không có máy chủ trung gian và không gửi dữ liệu sử dụng. Website này cũng không dùng cookie quảng cáo hay theo dõi.',
      },
      {
        q: 'Tại sao lần đầu mở Windows hiện cảnh báo xanh “Windows protected your PC” (SmartScreen)?',
        a: 'Vì iDock là dự án mã nguồn mở miễn phí độc lập chưa mua chứng chỉ ký số thương mại trả phí. Không nên tắt bảo vệ của Windows — thay vào đó, hãy luôn tải từ trang GitHub Releases chính thức, có thể kiểm tra mã SHA-256 ở mục Tải về, rồi bấm “More info” (Thông tin khác) → “Run anyway” (Vẫn chạy).',
      },
    ],
  },
  download: {
    eyebrow: 'Tải về miễn phí',
    title: 'Tải bản ổn định mới nhất cho Windows.',
    subtitle:
      'Miễn phí, mã nguồn mở, không cần đăng ký tài khoản. Dữ liệu phiên bản, dung lượng và mã kiểm tra SHA-256 được đồng bộ trực tiếp từ GitHub Releases.',
    versionMetaLabel: 'Bản ổn định mới nhất',
    osArchLabel: 'Windows 10 & 11 · 64-bit (x64)',
    detectedOsWindows: 'Bạn đang dùng Windows — chọn Bản cài đặt chuẩn bên dưới để bắt đầu nhanh nhất.',
    detectedOsOther:
      'Bạn đang truy cập từ điện thoại hoặc hệ điều hành khác — iDock là ứng dụng dành cho máy tính Windows 10 & 11 (64-bit). Hãy sao chép hoặc chia sẻ liên kết này để mở trên máy tính của bạn.',
    mobileShareBtn: 'Chia sẻ / Sao chép liên kết cho PC',
    mobileCopiedBtn: 'Đã sao chép liên kết — hãy mở trên máy tính Windows',
    recommendedTag: 'Khuyên dùng',
    downloadBtn: 'Tải ngay',
    allReleasesBtn: 'Xem tất cả phiên bản & tài liệu trên GitHub',
    advancedToggle: 'Kiểm tra mã toàn vẹn SHA-256 & lưu ý an toàn (không bắt buộc)',
    checksumTitle: 'Tự kiểm tra tính nguyên vẹn tệp tải về (SHA-256)',
    checksumSub:
      'Không bắt buộc: chạy lệnh sau trong PowerShell tại thư mục chứa tệp vừa tải và đối chiếu với mã SHA-256 công bố từ GitHub Releases:',
    smartScreenNote:
      'Mẹo an toàn: Luôn tải từ trang GitHub chính thức của iDock. Nếu Windows SmartScreen hỏi ở lần mở đầu tiên, hãy chọn Thông tin khác (More info) → Vẫn chạy (Run anyway) — không cần tắt bảo mật hệ thống.',
    copyChecksumBtn: 'Sao chép lệnh',
    copiedBtn: 'Đã chép',
    changelogTitle: 'Có gì mới trong phiên bản ổn định này',
    viewFullChangelog: 'Xem đầy đủ ghi chú phát hành',
    changelogModalTitle: 'Ghi chú phát hành iDock',
    closeBtn: 'Đóng',
    loading: 'Đang kiểm tra bản phát hành mới nhất…',
    noRelease: 'Chưa có phiên bản ổn định công khai nào.',
    unavailable: 'Tạm thời không kết nối được máy chủ GitHub. Bạn vẫn có thể tải trực tiếp trên trang GitHub Releases.',
    assetMissing: 'Tệp tải này tạm thời chưa có sẵn',
    githubBtn: 'Mở GitHub Releases',
    checksumMissing: 'Chưa có mã SHA-256 cho tệp này.',
    checksumConflict: 'Phát hiện mã kiểm tra không khớp — đã tạm ẩn để đảm bảo an toàn.',
    notesEmpty: 'Chưa có tóm tắt tiếng Việt cho bản cập nhật này. Xem ghi chú gốc trên GitHub.',
    noteGroups: {
      features: 'Tính năng mới',
      improvements: 'Cải thiện trải nghiệm',
      fixes: 'Sửa lỗi',
      performance: 'Hiệu suất & Trải nghiệm',
      important: 'Lưu ý quan trọng',
    },
    arm64Package: {
      id: 'arm64',
      title: 'Windows dùng chip ARM',
      subtitle: 'Dành cho máy tính Surface / Snapdragon',
      bullets: ['Xem hướng dẫn cài đặt chi tiết trong phần ghi chú phiên bản.'],
    },
    packages: [
      {
        id: 'installer',
        title: 'Bản cài đặt chuẩn',
        subtitle: 'Khuyên dùng · Bộ cài Windows (.exe)',
        recommended: true,
        bullets: [
          'Cài đặt theo người dùng (không cần quyền Admin), tự tạo lối tắt Start Menu',
          'Tùy chọn thêm lệnh idock vào PowerShell và nhúng sẵn âm thanh PC',
        ],
      },
      {
        id: 'portable',
        title: 'Bản giải nén chạy ngay',
        subtitle: 'Không cần cài đặt (.zip)',
        bullets: [
          'Giải nén rồi bấm đúp idock.exe để dùng ngay lập tức',
          'Gọn nhẹ, tiện lưu trong thư mục riêng hoặc chép sang USB',
        ],
      },
      {
        id: 'exe',
        title: 'Bản một tệp duy nhất',
        subtitle: 'Chỉ một tệp thực thi (.exe)',
        bullets: [
          'Tải đúng một tệp về và mở thẳng Control Hub không cần giải nén',
          'Đã tích hợp sẵn bộ giải mã âm thanh iPhone và đầy đủ tính năng',
        ],
      },
    ],
  },
  footer: {
    finalCta: {
      eyebrow: 'Sẵn sàng trải nghiệm?',
      title: 'Mang iPhone đến gần hơn với chiếc máy tính của bạn.',
      subtitle:
        'Tải bản ổn định miễn phí cho Windows 10 & 11 — xem màn hình, điều khiển bằng chuột phím, nghe loa PC và chuyển ảnh, tệp tin ngay tại chỗ.',
      primaryBtn: 'Tải iDock cho Windows',
      secondaryBtn: 'Kiểm tra tương thích',
    },
    tagline:
      'Xem màn hình, điều khiển chuột phím, nghe loa PC và chuyển ảnh, tệp iPhone ngay trên Windows — miễn phí, mã nguồn mở và hoạt động cục bộ.',
    privacyNote:
      'Ứng dụng desktop hoạt động 100% cục bộ (không cloud, không telemetry). Website này không đặt cookie theo dõi và chỉ đồng bộ thông tin phát hành công khai từ GitHub.',
    productCol: 'Sản phẩm',
    resourcesCol: 'Tài liệu',
    communityCol: 'Mã nguồn mở',
    links: {
      features: 'Tính năng',
      performance: 'Hiệu suất & Riêng tư',
      modes: 'Giao diện thực tế',
      useCases: 'Tình huống sử dụng',
      gettingStarted: 'Cài đặt & Tương thích',
      faq: 'Câu hỏi thường gặp',
      download: 'Tải về',
      readme: 'Giới thiệu (README)',
      compatibility: 'Bảng tương thích',
      architectureDoc: 'Kiến trúc & Báo cáo đo',
      changelog: 'Lịch sử phiên bản',
      github: 'Mã nguồn GitHub',
      issues: 'Báo lỗi & Góp ý',
      releases: 'Tất cả bản phát hành',
    },
    copyright: '© 2026 phohoccode · Dự án mã nguồn mở miễn phí (MIT / Apache-2.0), không trực thuộc Apple Inc. hay Microsoft Corp.',
  },
  pwa: {
    updateReady: 'Trang web vừa có bản cập nhật mới',
    reloadBtn: 'Tải lại',
    dismissAria: 'Đóng thông báo cập nhật',
    installWebApp: 'Lưu trang web thành ứng dụng',
  },
};
