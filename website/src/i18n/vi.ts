import type { Dictionary } from './types';

export const vi: Dictionary = {
  locale: 'vi',
  htmlLang: 'vi',
  meta: {
    title: 'iDock — Dùng iPhone ngay trên máy tính Windows',
    description:
      'Xem màn hình iPhone trên Windows, dùng chuột và bàn phím, nghe âm thanh và chuyển ảnh gốc. Tải iDock miễn phí.',
    ogTitle: 'iDock — Điều khiển iPhone ngay trên Windows',
    ogDescription:
      'Điều khiển iPhone, nghe qua loa máy tính và chuyển tệp bằng cáp hoặc Wi-Fi.',
    keywords:
      'iDock, điều khiển iPhone trên Windows, chiếu màn hình iPhone lên máy tính, truyền ảnh iPhone sang Windows, kéo thả tệp iPhone, âm thanh iPhone trên máy tính, AirPlay Windows, USB Wi-Fi',
  },
  nav: {
    features: 'Tính năng',
    modes: 'Xem ứng dụng',
    gettingStarted: 'Hướng dẫn',
    faq: 'Hỏi đáp',
    download: 'Tải xuống',
    downloadCta: 'Tải về',
    githubAria: 'Mở trang GitHub của iDock',
    themeToggleAria: 'Đổi giao diện sáng hoặc tối',
    langSwitchLabel: 'EN',
    langSwitchAria: 'Chuyển sang tiếng Anh',
    menuAria: 'Mở menu điều hướng',
    navAria: 'Điều hướng chính',
  },
  hero: {
    badge: 'Miễn phí · Mã nguồn mở · Windows 10 và 11, 64 bit',
    titleLine1: 'Điều khiển iPhone',
    titleLine2: 'ngay trên Windows.',
    subtitle:
      'Dùng chuột và bàn phím, nghe âm thanh, chuyển ảnh và tệp giữa iPhone với máy tính.',
    primaryCta: 'Tải cho Windows',
    secondaryCta: 'Dùng thử',
    laptopCaption: 'Bảng điều khiển và cửa sổ iPhone trên Windows',
    simNotice: 'Bạn đang dùng thử với dữ liệu mẫu. Không cần kết nối iPhone.',
    simResetBtn: 'Đặt lại',
    stats: [
      { value: 'Hình ảnh', label: 'Xem mượt mà trên màn hình lớn' },
      { value: 'Âm thanh', label: 'Nghe qua loa máy tính' },
      { value: 'Ảnh và tệp', label: 'Giữ nguyên chất lượng ảnh' },
      { value: 'Riêng tư', label: 'Kết nối trực tiếp' },
    ],
  },
  features: {
    eyebrow: 'Tính năng',
    title: 'Bạn có thể làm gì với iDock?',
    subtitle: 'Chọn Thử ngay để xem từng thao tác với dữ liệu mẫu.',
    tryBtn: 'Thử ngay',
    viewScreenBtn: 'Xem ảnh thật',
    items: [
      {
        icon: 'mirror',
        preset: 'display',
        num: '01',
        title: 'Xem màn hình iPhone',
        body: 'Xoay ngang để xem video hoặc xoay dọc để đọc tin nhắn.',
        scopeNote: 'Dùng cáp USB, Wi-Fi hoặc AirPlay để xem',
      },
      {
        icon: 'control',
        preset: 'input',
        num: '02',
        title: 'Điều khiển bằng chuột và bàn phím',
        body: 'Bấm để mở ứng dụng, gõ tiếng Việt và sao chép nội dung giữa hai thiết bị.',
        scopeNote: 'Trên iOS 17 trở lên, hãy bật Chế độ nhà phát triển',
      },
      {
        icon: 'audio',
        preset: 'audio',
        num: '03',
        title: 'Nghe qua máy tính',
        body: 'Nghe nhạc và xem video bằng loa hoặc tai nghe đang kết nối với máy tính.',
        scopeNote: 'Dùng được qua USB, Wi-Fi và AirPlay',
      },
      {
        icon: 'photos',
        preset: 'photos',
        num: '04',
        title: 'Lưu ảnh và video',
        body: 'Chọn nhiều ảnh và video cùng lúc, rồi lưu bản gốc về máy tính.',
        scopeNote: 'Dùng cáp USB để lưu ảnh mà không cần bật Chế độ nhà phát triển',
      },
      {
        icon: 'files',
        preset: 'files',
        num: '05',
        title: 'Chuyển tệp hai chiều',
        body: 'Kéo tài liệu vào thư mục iDock trên iPhone hoặc kéo tệp về máy tính.',
        scopeNote: 'Chỉ truy cập thư mục iDock và ứng dụng cho phép chia sẻ tệp',
      },
      {
        icon: 'connect',
        preset: 'handoff',
        num: '06',
        title: 'Dùng cáp hoặc Wi-Fi',
        body: 'Sau lần thiết lập đầu tiên, rút cáp để chuyển sang Wi-Fi và cắm lại để dùng USB.',
        scopeNote: 'Ghép đôi bằng cáp một lần, rồi dùng chung mạng Wi-Fi',
      },
    ],
    connectivity: {
      eyebrow: '3 cách kết nối',
      title: 'Bạn muốn kết nối thế nào?',
      compareLinkText: 'So sánh các cách sử dụng',
      methods: [
        {
          id: 'usb',
          flowLabel: 'USB',
          badge: 'Có dây',
          title: 'Dùng cáp USB',
          summary: 'Cài Apple Devices để Windows nhận ra iPhone khi bạn cắm cáp.',
          requirement: 'Chép ảnh và tệp qua cáp không cần bật Chế độ nhà phát triển.',
        },
        {
          id: 'wifi',
          flowLabel: 'Wi-Fi',
          badge: 'Không dây',
          title: 'Dùng Wi-Fi',
          summary: 'Ghép đôi bằng cáp một lần để điều khiển iPhone và chuyển tệp qua Wi-Fi.',
          requirement: 'Dùng chung Wi-Fi. Để điều khiển trên iOS 17 trở lên, hãy bật Chế độ nhà phát triển.',
        },
        {
          id: 'airplay',
          flowLabel: 'AirPlay',
          badge: 'Không cần cáp',
          title: 'Chỉ xem và nghe',
          summary: 'AirPlay là tính năng có sẵn trên iPhone để chiếu hình và phát tiếng qua Wi-Fi.',
          requirement: 'Dùng chung Wi-Fi. Không cần Chế độ nhà phát triển. Không điều khiển được bằng chuột hoặc bàn phím.',
        },
      ],
    },
  },
  useCases: {
    eyebrow: 'Ứng dụng hằng ngày',
    title: 'Dùng iPhone khi đang làm việc',
    subtitle: 'Trả lời tin nhắn, lấy ảnh hoặc hướng dẫn người khác ngay trên màn hình máy tính.',
    items: [
      {
        icon: 'work',
        category: 'Công việc',
        title: 'Trả lời tin nhắn',
        benefit: 'Gõ câu trả lời bằng bàn phím máy tính khi đang làm việc.',
      },
      {
        icon: 'photos',
        category: 'Ảnh và tài liệu',
        title: 'Lấy ảnh cho bài thuyết trình',
        benefit: 'Chọn ảnh trên iPhone rồi lưu bản gốc để đưa vào bài thuyết trình.',
      },
      {
        icon: 'present',
        category: 'Họp và học tập',
        title: 'Hướng dẫn từng bước',
        benefit: 'Chiếu màn hình iPhone để người xem làm theo từng thao tác của bạn.',
      },
      {
        icon: 'media',
        category: 'Giải trí',
        title: 'Xem video trên màn hình lớn',
        benefit: 'Phát video từ iPhone và nghe qua loa máy tính.',
        note: 'Một số nội dung được bảo vệ bản quyền có thể không trình chiếu được.',
      },
      {
        icon: 'dev',
        category: 'Ứng dụng',
        title: 'Thử một ứng dụng',
        benefit: 'Mở ứng dụng trên iPhone và dùng chuột thử các nút ngay trên Windows.',
      },
    ],
  },
  performance: {
    eyebrow: 'Khi dùng iDock',
    title: 'Hình ảnh, âm thanh và quyền riêng tư',
    subtitle: 'iDock tự điều chỉnh hình ảnh và âm thanh theo kết nối giữa iPhone và máy tính.',
    kpis: [
      {
        value: '60',
        counterTarget: '60',
        unit: 'FPS',
        label: 'Hình ảnh mượt mà',
        detail: 'Chuyển động tự nhiên, phản hồi nhanh.',
      },
      {
        value: '0',
        counterTarget: '0',
        unit: 'khung hình rơi',
        label: 'Kết nối ổn định',
        detail: 'Không ghi nhận rơi khung hình trong bài kiểm thử 5 phút.',
      },
      {
        value: '~158',
        counterTarget: '158',
        counterPrefix: '~',
        unit: 'MB RAM',
        label: 'Tiết kiệm bộ nhớ',
        detail: 'Nhẹ nhàng khi sử dụng cùng các ứng dụng khác.',
      },
      {
        value: '1–3',
        unit: '% CPU',
        label: 'Ít tốn tài nguyên',
        detail: 'Hạn chế ảnh hưởng đến công việc trên máy tính.',
      },
    ],
    conditionFootnote:
      'Kết quả kiểm thử trên iPhone 14 Pro và Windows 11 (Intel Core i5-11400H) trong 5 phút. Kết quả tùy thiết bị và mạng.',
    trustEyebrow: 'Điều bạn cần biết',
    pillars: [
      {
        icon: 'local',
        badge: 'Kết nối trực tiếp',
        title: 'Dữ liệu đi đâu?',
        description: 'iDock chuyển hình ảnh, âm thanh và tệp giữa hai thiết bị qua cáp hoặc mạng Wi-Fi của bạn.',
      },
      {
        icon: 'open',
        badge: 'Mã nguồn mở',
        title: 'Dùng miễn phí',
        description: 'Bạn không cần tạo tài khoản. Mọi người đều có thể xem mã nguồn iDock trên GitHub.',
      },
      {
        icon: 'verified',
        badge: 'Kết quả thử nghiệm',
        title: 'Máy của tôi chạy thế nào?',
        description: 'Độ mượt phụ thuộc vào iPhone, máy tính và chất lượng kết nối. Bạn có thể xem cách chúng tôi đo bên dưới.',
      },
    ],
    detailsToggle: 'Xem kết quả kiểm thử chi tiết',
    detailsSubtitle: 'Xem thiết bị đã dùng, cách đo và kết quả trong lần thử kéo dài 5 phút.',
    pipelineTitle: '4 bước đưa iPhone lên Windows',
    pipelineSteps: [
      {
        stage: '1. Truyền trực tiếp',
        tech: 'USB hoặc Wi-Fi nội bộ',
        detail: 'Kết nối thẳng giữa iPhone và máy tính, không qua máy chủ trung gian.',
      },
      {
        stage: '2. Xử lý hình ảnh',
        tech: 'Đồ họa sẵn có Windows',
        detail: 'Ưu tiên phần cứng sẵn có trên máy để giữ hình ảnh rõ nét và nhẹ CPU.',
      },
      {
        stage: '3. Tự thích nghi',
        tech: 'Điều chỉnh theo kết nối',
        detail: 'Tự cân chỉnh nhịp hiển thị và hỗ trợ giữ ổn định khi dùng Wi-Fi.',
      },
      {
        stage: '4. Âm thanh đồng bộ',
        tech: 'Tích hợp sẵn bên trong',
        detail: 'Phát trực tiếp ra loa máy tính và tự nối lại khi bạn đổi tai nghe.',
      },
    ],
    tableTitle: 'Tóm tắt kết quả thử nghiệm (iPhone 14 Pro · Windows 11)',
    tableSubtitle: 'Máy thử nghiệm: Intel Core i5-11400H, đồ họa tích hợp Intel UHD.',
    tableHeaders: ['Chế độ thử nghiệm', 'Hình ảnh', 'Độ ổn định', 'Tài nguyên máy', 'Âm thanh'],
    tableRows: [
      {
        scenario: 'USB · Chất lượng cao (5 phút)',
        dxvaP95: 'Mượt, rõ chữ',
        drops: '0 khung hình rơi',
        resources: 'Nhẹ CPU · ~158 MB RAM',
        audioSync: 'Ổn định, không ngắt tiếng',
      },
      {
        scenario: 'Wi-Fi nội bộ ổn định (5 phút)',
        dxvaP95: 'Mượt, rõ chữ',
        drops: '0 khung hình rơi',
        resources: 'Nhẹ CPU · Bộ nhớ ổn định',
        audioSync: 'Ổn định, không ngắt tiếng',
      },
      {
        scenario: 'Cửa sổ hiển thị 60 FPS (USB)',
        dxvaP95: 'Đạt mức 60 FPS',
        drops: '0 khung hình rơi',
        resources: 'Khoảng 1–3% CPU',
        audioSync: 'Đồng bộ hình và tiếng',
      },
      {
        scenario: 'AirPlay Chỉ xem (Wi-Fi)',
        dxvaP95: 'Hiển thị trực tiếp',
        drops: 'Hoạt động ổn định',
        resources: 'Không chạy tiến trình phụ',
        audioSync: 'Phát thẳng ra loa máy tính',
      },
    ],
    methodologyNote:
      'Mỗi lần thử kéo dài tối đa 5 phút trên cùng một máy tính với mạng ổn định. Chúng tôi chưa đo khi chạy liên tục nhiều giờ.',
    limitationsNote:
      'Hiệu suất thực tế phụ thuộc vào đời iPhone, cáp USB, cấu hình máy tính và chất lượng Wi-Fi của bạn.',
    methodologyLinkText: 'Xem báo cáo kiểm thử chi tiết',
    architectureLinkText: 'Tìm hiểu cách iDock hoạt động',
  },
  modes: {
    label: 'Giao diện thực tế iDock',
    eyebrow: 'Giao diện trên Windows',
    title: 'Xem trước iDock',
    subtitle: 'Chọn một màn hình để xem các nút và cách dùng.',
    tabs: {
      gui: { label: 'Ứng dụng' },
      cli: {
        label: 'PowerShell',
        headline: 'Dùng iDock bằng lệnh',
        description: 'PowerShell là công cụ chạy lệnh trên Windows. Để thử trên máy tính, hãy chọn thêm lệnh iDock khi cài đặt.',
        sourceBuildLink: 'Cách tạo bản cài từ mã nguồn',
        previewLabel: 'Kết quả minh họa',
        runningLabel: 'Đang mô phỏng…',
        progressLabel: 'Đang mô phỏng kiểm tra',
        copyBtn: 'Sao chép',
        copiedBtn: 'Đã chép',
        commands: [
          {
            id: 'version',
            command: 'idock --version | Out-Host',
            summary: 'Xem phiên bản iDock đã cài',
            output: [{ delayMs: 0, lines: ['idock {version}'] }],
          },
          {
            id: 'doctor',
            command: 'idock doctor',
            summary: 'Tìm nguyên nhân iPhone không kết nối và xem cách sửa',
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
            summary: 'Ghép đôi qua cáp để lần sau dùng Wi-Fi',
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
            summary: 'Kết nối với iPhone qua Wi-Fi sau khi ghép đôi',
            output: [
              { delayMs: 0, lines: ['[INFO] Đang tìm iPhone đã ghép đôi trên cùng mạng Wi-Fi…'] },
              { delayMs: 360, lines: ['[OK]   Đã tìm thấy iPhone', '[INFO] Đang mở hình ảnh, điều khiển và âm thanh máy tính…'] },
              { delayMs: 300, lines: ['[OK]   Kết nối Wi-Fi thành công!', '[INFO] Cửa sổ iPhone đã sẵn sàng (nhấn Ctrl+Shift+F để xem tốc độ).'] },
              { delayMs: 450, lines: ['[INFO] Đã đóng cửa sổ chiếu màn hình.'] },
            ],
          },
          {
            id: 'probe',
            command: 'idock probe-stream --seconds 10 --prod-audio',
            summary: 'Kiểm tra hình và tiếng qua cáp trong 10 giây',
            output: [
              { delayMs: 0, lines: ['[INFO] Đang kết nối iPhone qua cáp USB…'] },
              { delayMs: 280, lines: ['[INFO] Đang kiểm tra độ mượt và âm thanh trong 10 giây…'], progress: 25 },
              { delayMs: 395, lines: [], progress: 70 },
              { delayMs: 330, lines: [], progress: 100 },
              { delayMs: 230, lines: ['Kết quả minh họa (10 giây, USB):', '  Độ mượt hình ảnh : 60 hình/giây', '  Khung hình rơi   : 0', '  Âm thanh máy tính: Ổn định, không ngắt tiếng'] },
              { delayMs: 190, lines: ['[INFO] Cắm iPhone và chạy lệnh này để tự đo trên máy của bạn.'] },
            ],
          },
          {
            id: 'demo',
            command: 'idock demo',
            summary: 'Thử iDock khi chưa có iPhone',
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
    eyebrow: 'Hướng dẫn',
    title: 'Bắt đầu với iDock',
    subtitle: 'Kiểm tra thiết bị, rồi chọn cách bạn muốn kết nối.',
    requirementsTitle: 'Thiết bị của tôi có dùng được không?',
    setupTabsLabel: 'Chọn cách kết nối',
    shortcutsToggle: 'Xem phím tắt và thao tác chuột',
    shortcuts: [
      { keys: 'Bấm hoặc kéo', action: 'Chạm hoặc vuốt' },
      { keys: 'Ctrl + Cuộn', action: 'Thu phóng 2 ngón' },
      { keys: 'Bấm chuột phải', action: 'Quay lại' },
      { keys: 'Ctrl + Shift + R', action: 'Xoay ngang 90°' },
      { keys: 'Ctrl + Shift + T', action: 'Ghim trên cùng' },
      { keys: 'Ctrl + Shift + S', action: 'Chụp màn hình' },
      { keys: 'Ctrl + Shift + H', action: 'Nút Home' },
      { keys: 'Ctrl + Shift + F', action: 'Xem thông số kết nối' },
      { keys: 'Kéo thả tệp', action: 'Gửi vào Thư mục iDock' },
    ],
  },
  faq: {
    eyebrow: 'Hỏi đáp',
    title: 'Câu hỏi thường gặp',
    subtitle: 'Chọn câu hỏi để xem hướng dẫn.',
    docsLinkText: 'Xem thêm hướng dẫn',
    items: [
      {
        q: 'iDock có miễn phí không?',
        a: 'Có. Bạn có thể dùng iDock mà không cần tạo tài khoản hay trả phí.'
      },
      {
        q: 'Tôi cần cài gì trên iPhone?',
        a: 'Với iOS 17 trở lên, bạn không cần cài thêm ứng dụng. Để điều khiển trên iOS 15 hoặc 16, bạn cần ứng dụng hỗ trợ.'
      },
      {
        q: 'Khi nào cần bật Chế độ nhà phát triển?',
        a: 'Trên iOS 17 trở lên, tùy chọn này cho phép dùng chuột và bàn phím. AirPlay và chép tệp qua cáp không cần bật.'
      },
      {
        q: 'Tôi có thể dùng mà không cần cáp không?',
        a: 'Để điều khiển qua Wi-Fi, ghép đôi bằng cáp lần đầu. Nếu chỉ xem và nghe, dùng AirPlay ngay trên iPhone.'
      },
      {
        q: 'Tôi gõ tiếng Việt bằng cách nào?',
        a: 'Trong Cài đặt, chọn kiểu gõ tiếng Việt bạn thường dùng, Telex hoặc VNI. Sau đó gõ bằng bàn phím máy tính.'
      },
      {
        q: 'Làm sao đổi ngôn ngữ iDock?',
        a: 'Vào Cài đặt, tìm Ngôn ngữ rồi chọn Tiếng Việt hoặc English. Chọn Tự động để dùng ngôn ngữ theo Windows.'
      },
      {
        q: 'Ảnh lưu về máy tính có bị giảm chất lượng không?',
        a: 'iDock lưu bản gốc của ảnh và video bạn chọn trong thư viện iPhone.'
      },
      {
        q: 'Tôi có thể gửi tài liệu sang iPhone không?',
        a: 'Kéo tài liệu vào thư mục iDock hoặc ứng dụng hỗ trợ chia sẻ tệp. Trên iPhone, mở Tệp rồi chọn Trên iPhone và iDock.'
      },
      {
        q: 'Máy tính không nhận iPhone qua cáp thì làm sao?',
        a: 'Cài Apple Devices để Windows nhận ra iPhone. Cắm cáp, mở khóa iPhone và chọn Tin cậy nếu đây là máy tính của bạn.'
      },
      {
        q: 'Vì sao tôi không tìm thấy iPhone qua Wi-Fi?',
        a: 'Kiểm tra hai thiết bị có dùng chung Wi-Fi không. Nếu chưa ghép đôi, hãy cắm cáp và thiết lập Wi-Fi trong iDock.'
      },
      {
        q: 'Đã kết nối nhưng màn hình vẫn đen?',
        a: 'Mở mục Kiểm tra trong iDock. Nếu Windows thiếu tiện ích phát video, xem hướng dẫn trong phần So sánh các chế độ.'
      },
      {
        q: 'Vì sao tôi không nghe thấy âm thanh?',
        a: 'Bật âm thanh iPhone trong iDock và kiểm tra âm lượng. Trong Cài đặt, chọn đúng loa hoặc tai nghe.'
      },
      {
        q: 'Vì sao tôi chỉ xem được mà không bấm được?',
        a: 'AirPlay chỉ cho phép xem và nghe. Hãy chọn điều khiển qua cáp hoặc Wi-Fi và kiểm tra Chế độ nhà phát triển.'
      },
      {
        q: 'Dữ liệu của tôi có đi qua máy chủ khác không?',
        a: 'iDock truyền hình ảnh, âm thanh và tệp trực tiếp giữa iPhone và máy tính qua cáp hoặc Wi-Fi.'
      },
      {
        q: 'Windows cảnh báo khi mở ứng dụng, tôi nên làm gì?',
        a: 'Windows SmartScreen giúp cảnh báo về ứng dụng lạ. Chỉ tải từ trang iDock chính thức trên GitHub và dừng lại nếu chưa chắc chắn.'
      }
    ],
  },
  download: {
    eyebrow: 'Tải miễn phí',
    title: 'Tải iDock cho Windows',
    subtitle: 'Nếu đây là lần đầu bạn dùng iDock, hãy chọn Bản cài đặt.',
    detectedOsOther: 'Bạn cần máy tính Windows 10 hoặc 11, 64 bit (x64). Gửi liên kết này sang máy tính để tải iDock.',
    mobileShareBtn: 'Gửi liên kết sang máy tính',
    mobileCopiedBtn: 'Đã sao chép liên kết',
    recommendedTag: 'Khuyên dùng',
    downloadBtn: 'Tải ngay',
    allReleasesBtn: 'Xem các phiên bản khác',
    advancedToggle: 'Thông tin phiên bản và kiểm tra tệp',
    checksumTitle: 'Kiểm tra tệp tải xuống',
    checksumSub: 'SHA-256 là mã kiểm tra tệp. Mở PowerShell trong thư mục tải về, chạy lệnh bên dưới và so sánh hai mã.',
    smartScreenNote: 'Nếu mã không khớp, đừng mở tệp. Hãy tải lại từ trang GitHub chính thức của iDock.',
    copyChecksumBtn: 'Sao chép lệnh',
    copiedBtn: 'Đã chép',
    changelogTitle: 'Có gì mới',
    viewFullChangelog: 'Xem ghi chú đầy đủ',
    changelogModalTitle: 'Ghi chú phát hành iDock',
    closeBtn: 'Đóng',
    loading: 'Đang kiểm tra bản mới nhất…',
    noRelease: 'Chưa có phiên bản ổn định công khai.',
    unavailable: 'Chưa kiểm tra được bản mới nhất. Bạn có thể xem các bản tải trên GitHub.',
    assetMissing: 'Tệp tạm chưa có sẵn',
    githubBtn: 'Xem bản tải trên GitHub',
    checksumMissing: 'Chưa có mã SHA-256 cho tệp này.',
    checksumConflict: 'Các mã kiểm tra không khớp. Đừng mở tệp này.',
    notesEmpty: 'Xem ghi chú phát hành gốc trên GitHub.',
    noteGroups: {
      features: 'Tính năng mới',
      improvements: 'Cải thiện trải nghiệm',
      fixes: 'Sửa lỗi',
      performance: 'Hiệu suất & Trải nghiệm',
      important: 'Lưu ý quan trọng',
    },
    arm64Package: {
      id: 'arm64',
      title: 'Windows ARM64',
      subtitle: 'Surface / Snapdragon',
      bullets: ['Xem hướng dẫn cài đặt trong ghi chú phiên bản.'],
    },
    packages: [
      {
        id: 'installer',
        title: 'Bản cài đặt',
        subtitle: 'Phù hợp với hầu hết người dùng',
        recommended: true,
        bullets: [
          'Mở tệp tải về và làm theo hướng dẫn.',
          'Sau khi cài, mở iDock từ trình đơn Bắt đầu của Windows.',
        ],
      },
      {
        id: 'portable',
        title: 'Bản không cần cài đặt',
        subtitle: 'Giải nén rồi mở để sử dụng',
        bullets: [
          'Bấm chuột phải vào tệp vừa tải và chọn Giải nén tất cả.',
          'Mở thư mục vừa giải nén và chạy idock.exe.',
        ],
      },
      {
        id: 'exe',
        title: 'Bản một tệp',
        subtitle: 'Tải về và mở trực tiếp',
        bullets: [
          'Mở tệp iDock vừa tải về.',
          'Không cần cài đặt hay giải nén.',
        ],
      },
    ],
  },
  footer: {
    tagline: 'Điều khiển iPhone và chuyển tệp ngay trên Windows.',
    privacyNote: 'iDock kết nối trực tiếp với iPhone. Trang web không dùng cookie để theo dõi bạn.',
    productCol: 'Sản phẩm',
    resourcesCol: 'Tài liệu',
    communityCol: 'Mã nguồn mở',
    links: {
      features: 'Tính năng',
      performance: 'Hiệu năng và quyền riêng tư',
      modes: 'Giao diện thật',
      useCases: 'Ứng dụng',
      gettingStarted: 'Hướng dẫn',
      faq: 'Hỏi đáp',
      download: 'Tải xuống',
      readme: 'Hướng dẫn sử dụng',
      compatibility: 'Thiết bị hỗ trợ',
      architectureDoc: 'Cách iDock hoạt động',
      changelog: 'Phiên bản mới',
      github: 'GitHub',
      issues: 'Báo lỗi và góp ý',
      releases: 'Các phiên bản đã phát hành',
    },
    copyright: '© 2026 phohoccode · Mã nguồn mở (MIT / Apache-2.0), không trực thuộc Apple Inc. hay Microsoft Corp.',
  },
  pwa: {
    updateReady: 'Đã có bản mới của trang web',
    reloadBtn: 'Tải lại',
    dismissAria: 'Đóng thông báo cập nhật',
    installWebApp: 'Thêm trang web vào màn hình chính',
  },
};
