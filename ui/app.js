(() => {
  'use strict';

  // ==================== i18n ====================
  const I18N = {
    'zh-CN': {
      compose: '写邮件', signIn: '登录账号', newCategory: '新建分类', allInboxes: '所有收件箱',
      otherAccounts: '未分类', dropToUncat: '松开移回「未分类」',
      groupsLabel: '分类分组', viewError: '查看错误详情',
      emptyCatHint: '拖邮箱到这里，或点 + 登录', copyEmail: '复制这个邮箱', emailCopied: '已复制邮箱：{email}',
      syncNow: '立即同步', editAccount: '编辑账户', deleteAccount: '删除账户', moveToCat: '移至分类',
      uncategorized: '未分类', syncCat: '同步该分类', addHere: '在此添加账号', renameCat: '重命名', editCat: '编辑分类', deleteCat: '删除分类',
      filterAll: '全部', filterUnread: '未读', filterStarred: '星标',
      searchPlaceholder: '搜索邮件主题、发件人或正文…', syncAllLabel: '点击同步', syncingLabel: '正在同步…',
      justSynced: '不到 1 分钟前同步', minsAgoSynced: '{n} 分钟前同步', hoursAgoSynced: '{n} 小时前同步',
      reply: '回复', replyAll: '回复全部', forward: '转发',
      emptyTitle: '选择一封邮件开始阅读', emptySub: '本地离线检索 · 快捷键高效处理',
      noMessages: '当前视图暂无邮件', loading: '正在加载…',
      remoteBlocked: '已拦截远程图片以保护隐私', loadImages: '加载远程图片',
      selectedCount: '已选 {n} 封', sentToast: '邮件已发送',
      movedCatToast: '已移至「{name}」', uncatToast: '已移回「未分类」',
      catCreated: '已创建分类「{name}」', catUpdated: '已更新分类「{name}」', catDeleted: '已删除分类「{name}」',
      save: '保存', cancel: '取消', close: '关闭', done: '完成', delete: '删除',
      settings: '设置', tabDisplay: '外观与显示', tabTray: '托盘与同步', tabAccounts: '账户管理',
      uiScale: '界面大小', uiScaleHelp: '等比缩放整个工作台与弹窗',
      small: '小', medium: '中', large: '大',
      density: '邮件列表密度', compact: '紧凑', comfortable: '标准', spacious: '宽松',
      theme: '主题模式', system: '跟随系统', light: '浅色', dark: '深色',
      language: '语言', showAvatars: '显示发件人圆形头像', darkMailContent: '深色模式反色邮件正文',
      blockImages: '默认拦截远程图片', closeToTray: '关闭窗口时最小化到托盘并释放 WebView2 内存',
      addTitle: '登录邮箱账号', addSub: '支持 Google / Microsoft 一键登录，及其他自定义域名邮箱',
      targetCat: '归入分类', googleSignIn: '使用 Google 账号直接登录',
      googleSub: 'Gmail 与 Google Workspace 学校/组织邮箱',
      msSignIn: '使用 Microsoft 账号登录', msSub: 'Outlook / Hotmail / Microsoft 365',
      otherSignIn: '其他邮箱 / 自定义域名', otherSub: '自动识别 MX 记录，支持 QQ / 163 / iCloud / 企业邮 / IMAP',
      testAndSignIn: '测试并登录', serverSettings: '服务器设置',
      waitingAuth: '正在等待浏览器完成授权…', copyAuthLink: '复制授权链接', linkCopied: '已复制授权链接',
      oauthOrgBlocked: '该组织/政府邮箱可能受管理员策略限制（未放行第三方 OAuth 或未开通 Gmail 邮箱）。若允许密码/授权码，可改用下方「其他邮箱 / 自定义域名」。',
      noteNoMxGoogle: 'Google Workspace 账号禁止原密码直连 IMAP，请直接点上方「使用 Google 账号直接登录」并在授权页勾选 Gmail 邮件权限。若组织关闭 IMAP，软件将自动切换 Gmail HTTPS API 同步。',
      noteNoMxMicrosoft: '检测到该子域名没有 MX 邮件接收记录，父域使用 Microsoft 365。',
      noteGoogleWorkspace: '该域名使用 Google Workspace，建议直接点上方 Google 一键登录。',
      noteMicrosoft365: '该域名使用 Microsoft 365，建议直接点上方 Microsoft 一键登录。',
      noteAppPasswordQQ: 'QQ / 腾讯企业邮请在网页端开启 IMAP/SMTP，并填写「授权码」。',
      noteAppPassword163: '网易邮箱请先开启 IMAP/SMTP，并填写「客户端授权码」。',
      noteAppPasswordIcloud: 'iCloud 邮箱需在 account.apple.com 生成「App 专用密码」。',
      noteAppPasswordYahoo: 'Yahoo 邮箱需开启两步验证并生成「应用密码」。',
      noteNoMxDomain: '未查到该域名的 MX 邮件记录，可能未开通收信服务或需手动填写服务器地址。',
      noteCustomGuessed: '未匹配到已知服务商，已按域名预填常见服务器地址，请核对。',
      kbdSwitch: '上下切换邮件', kbdCompose: '撰写新邮件', kbdReply: '回复当前邮件', kbdArchive: '归档当前邮件',
      kbdDelete: '删除当前邮件', kbdSearch: '聚焦搜索框',
      markAllRead: '一键全部已读',
      markAllReadShort: '全部已读',
      markReadBtn: '标为已读',
      markUnreadBtn: '标为未读',
      confirmMarkAllTitle: '确认全部标为已读',
      confirmMarkAllBtn: '全部标为已读',
      markAllReadConfirm: '确定将「{name}」中全部 {n} 封未读邮件标为已读吗？（会同步回邮箱服务器）',
      markAllReadDone: '已将 {n} 封未读邮件标为已读',
      noUnreadToMark: '当前没有未读邮件',
      noUnreadEmpty: '当前没有未读邮件',
      noStarredEmpty: '当前没有星标邮件',
      noSearchEmpty: '未找到匹配的邮件',
      viewAllMessages: '查看全部邮件',
      clearSearch: '清除搜索',
      refreshAll: '刷新全部',
      refreshingAll: '正在从服务器刷新全部邮件…',
      collapseRecent: '仅看最新 {n} 封',
      collapseShort: '收起',
      limitShort: '{n} 封',
      limitCountCompact: '{shown} / {total}',
      limitAllCompact: '全部 {total}',
      moreOlderHint: '还有 {n} 封更早邮件 · 刷新全部',
      showingRecent: '仅加载最新 {n} 封',
      showingRecentTotal: '仅显示最新 {n} 封 · 共 {total} 封',
      showingAll: '已展开全部 · 共 {total} 封',
      syncLimitLabel: '默认加载最新邮件数',
      syncLimitHelp: '日常启动与自动同步只拉取最新 N 封以保持轻量；点击列表顶部「刷新全部」可随时拉取更多。',
    },
    en: {
      compose: 'Compose', signIn: 'Sign In', newCategory: 'New Group', allInboxes: 'All Inboxes',
      otherAccounts: 'Uncategorized', dropToUncat: 'Drop here to uncategorize',
      groupsLabel: 'Groups', viewError: 'View error details',
      emptyCatHint: 'Drop account here or click +', copyEmail: 'Copy email address', emailCopied: 'Copied: {email}',
      syncNow: 'Sync Now', editAccount: 'Edit Account', deleteAccount: 'Delete Account', moveToCat: 'Move to group',
      uncategorized: 'Uncategorized', syncCat: 'Sync group', addHere: 'Add account here', renameCat: 'Rename', editCat: 'Edit group', deleteCat: 'Delete group',
      filterAll: 'All', filterUnread: 'Unread', filterStarred: 'Starred',
      searchPlaceholder: 'Search subject, sender, or body…', syncAllLabel: 'Sync now', syncingLabel: 'Syncing…',
      justSynced: 'Synced <1m ago', minsAgoSynced: 'Synced {n}m ago', hoursAgoSynced: 'Synced {n}h ago',
      reply: 'Reply', replyAll: 'Reply All', forward: 'Forward',
      emptyTitle: 'Select a message to read', emptySub: 'Offline search · Keyboard triage',
      noMessages: 'No messages in this view', loading: 'Loading…',
      remoteBlocked: 'Remote images blocked for privacy', loadImages: 'Load images',
      selectedCount: '{n} selected', sentToast: 'Message sent',
      movedCatToast: 'Moved to "{name}"', uncatToast: 'Moved to Uncategorized',
      catCreated: 'Created group "{name}"', catUpdated: 'Updated group "{name}"', catDeleted: 'Deleted group "{name}"',
      save: 'Save', cancel: 'Cancel', close: 'Close', done: 'Done', delete: 'Delete',
      settings: 'Settings', tabDisplay: 'Display', tabTray: 'Tray & Sync', tabAccounts: 'Accounts',
      uiScale: 'Interface size', uiScaleHelp: 'Scale the entire workspace and dialogs',
      small: 'Small', medium: 'Medium', large: 'Large',
      density: 'List density', compact: 'Compact', comfortable: 'Standard', spacious: 'Spacious',
      theme: 'Theme', system: 'System', light: 'Light', dark: 'Dark',
      language: 'Language', showAvatars: 'Show sender avatars', darkMailContent: 'Darken email body in dark mode',
      blockImages: 'Block remote images by default', closeToTray: 'Hide to tray on close & unload WebView2 RAM',
      addTitle: 'Sign In Account', addSub: 'One-click Google / Microsoft OAuth or any custom domain IMAP/SMTP',
      targetCat: 'Target group', googleSignIn: 'Sign in with Google',
      googleSub: 'Gmail & Google Workspace accounts',
      msSignIn: 'Sign in with Microsoft', msSub: 'Outlook / Hotmail / Microsoft 365',
      otherSignIn: 'Other email / custom domain', otherSub: 'Auto-detects MX records for QQ, 163, iCloud, corporate mail & IMAP',
      testAndSignIn: 'Test & sign in', serverSettings: 'Server settings',
      waitingAuth: 'Waiting for browser authorization…', copyAuthLink: 'Copy auth link', linkCopied: 'Auth link copied',
      oauthOrgBlocked: 'This org/gov account may be restricted by admin policy (OAuth blocked or no Gmail mailbox). Try "Other email / custom domain" below if password login is allowed.',
      noteNoMxGoogle: 'Google Workspace accounts block password IMAP logins. Click "Sign in with Google" above and check the Gmail permission box. If IMAP is disabled by your org, Gmail HTTPS API fallback runs automatically.',
      noteNoMxMicrosoft: 'No MX record found on this subdomain; parent domain uses Microsoft 365.',
      noteGoogleWorkspace: 'This domain uses Google Workspace. One-click Google sign-in is recommended.',
      noteMicrosoft365: 'This domain uses Microsoft 365. One-click Microsoft sign-in is recommended.',
      noteAppPasswordQQ: 'Enable IMAP/SMTP in QQ / Exmail settings and enter an Authorization Code.',
      noteAppPassword163: 'Enable IMAP/SMTP in NetEase mail settings and enter a client Authorization Code.',
      noteAppPasswordIcloud: 'Generate an App-Specific Password at account.apple.com.',
      noteAppPasswordYahoo: 'Enable 2-Step Verification and generate an App Password for Yahoo Mail.',
      noteNoMxDomain: 'No MX record found. It may not host email or needs manual IMAP/SMTP servers below.',
      noteCustomGuessed: 'Unknown provider — standard server hostnames pre-filled. Please verify.',
      kbdSwitch: 'Next / prev mail', kbdCompose: 'Compose', kbdReply: 'Reply', kbdArchive: 'Archive',
      kbdDelete: 'Trash', kbdSearch: 'Focus search',
      markAllRead: 'Mark all read',
      markAllReadShort: 'Read all',
      markReadBtn: 'Mark read',
      markUnreadBtn: 'Mark unread',
      confirmMarkAllTitle: 'Mark all as read?',
      confirmMarkAllBtn: 'Mark all read',
      markAllReadConfirm: 'Mark all {n} unread messages in "{name}" as read? (Syncs back to the server)',
      markAllReadDone: 'Marked {n} messages as read',
      noUnreadToMark: 'No unread messages here',
      noUnreadEmpty: 'All caught up — no unread messages',
      noStarredEmpty: 'No starred messages',
      noSearchEmpty: 'No matching messages',
      viewAllMessages: 'Show all messages',
      clearSearch: 'Clear search',
      refreshAll: 'Refresh all',
      refreshingAll: 'Refreshing full message list from server…',
      collapseRecent: 'Show latest {n}',
      collapseShort: 'Collapse',
      limitShort: '{n}',
      limitCountCompact: '{shown} / {total}',
      limitAllCompact: 'All {total}',
      moreOlderHint: '{n} older messages · Refresh all',
      showingRecent: 'Loading latest {n} only',
      showingRecentTotal: 'Latest {n} · {total} cached',
      showingAll: 'Showing all · {total} total',
      syncLimitLabel: 'Default latest messages to load',
      syncLimitHelp: 'Keep startup and auto-sync fast by fetching only the latest N messages. Click "Refresh all" above the list anytime for more.',
    },
  };

  function t(key, vars = {}) {
    const lang = state.settings.language || 'zh-CN';
    let s = (I18N[lang] && I18N[lang][key]) || I18N['zh-CN'][key] || key;
    for (const [k, v] of Object.entries(vars)) s = s.replace(`{${k}}`, String(v));
    return s;
  }

  // ==================== State ====================
  const COLORS = ['#3B6CF5', '#059669', '#D97706', '#E11D48', '#0891B2', '#7C3AED', '#EA580C', '#64748B'];
  const state = {
    categories: [],
    accounts: [],
    folders: [],
    settings: {
      theme: 'system', uiScale: 'medium', listDensity: 'comfortable', language: 'zh-CN',
      closeToTray: true, darkMailContent: false, blockRemoteImages: true, showAvatars: true,
      markReadDelayMs: 800, sidebarWidth: 248, listWidth: 340, syncLimit: 10,
    },
    oauthConfigured: { google: false, microsoft: false },
    syncing: new Set(),
    expandedAccounts: JSON.parse(localStorage.getItem('jmr.expandedAccs') || '{}'),
    view: { scope: 'all', id: '', title: '' },
    filter: 'all',
    sort: 'newest',
    query: '',
    messages: [],
    total: 0,
    selectedMsgId: null,
    activeDetail: null,
    checkedIds: new Set(),
    allowImagesFor: new Set(),
    darkBodyOverride: new Map(),
    draggingAccountId: null,
    draggingCategoryId: null,
    showAllInView: false,
    keepInUnreadId: null,
    dataDir: '',
    activeModal: null, // 'addAccount' | 'compose' | 'editAccount' | 'settings' | 'newCat' | 'confirm'
    oauthFlow: { state: 'idle', provider: '', authUrl: '', error: '' },
  };

  let msgLoadSeq = 0;
  let pendingSettingsSave = 0;
  let sseMsgTimer = null;
  let sseSyncTimer = null;
  let modalOnCancel = null;

  const $ = (sel, root = document) => root.querySelector(sel);
  const esc = (s) => String(s ?? '').replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');

  const movingAccounts = new Set();
  const hoverExpandTimers = new Map();

  function toast(msg, kind = 'info') {
    const stack = $('#toast-stack');
    const text = String(msg ?? '').trim();
    if (!text) return;
    const existing = Array.from(stack.children).find(
      (n) => n.dataset.msg === text && n.dataset.kind === kind
    );
    if (existing) {
      clearTimeout(existing._hideTimer);
      clearTimeout(existing._rmTimer);
      existing.style.opacity = '1';
      existing.style.transform = 'translateY(0)';
      existing.classList.remove('pulse');
      void existing.offsetWidth;
      existing.classList.add('pulse');
      scheduleToastDismiss(existing);
      return;
    }
    while (stack.children.length >= 3) {
      const oldest = stack.firstElementChild;
      if (oldest) {
        clearTimeout(oldest._hideTimer);
        clearTimeout(oldest._rmTimer);
        oldest.remove();
      }
    }
    const el = document.createElement('div');
    el.className = `toast ${kind}`;
    el.dataset.msg = text;
    el.dataset.kind = kind;
    el.textContent = text;
    stack.appendChild(el);
    scheduleToastDismiss(el);
  }

  function scheduleToastDismiss(el) {
    el._hideTimer = setTimeout(() => {
      el.style.opacity = '0';
      el.style.transform = 'translateY(4px)';
      el._rmTimer = setTimeout(() => el.remove(), 220);
    }, 2800);
  }

  function clearAllDragTimers() {
    for (const tid of hoverExpandTimers.values()) clearTimeout(tid);
    hoverExpandTimers.clear();
  }

  function openAccountErrorModal(acc) {
    state.activeModal = 'accError';
    openModal('同步异常详情', acc.email);
    $('#modal-body').innerHTML = `
      <div class="alert-box alert-danger" style="white-space:pre-wrap;word-break:break-word;font-size:0.8rem">${esc(acc.lastError || '未知同步错误')}</div>
    `;
    const foot = $('#modal-foot');
    foot.classList.remove('hidden');
    foot.innerHTML = `
      <button type="button" class="btn btn-danger" id="err-del">${esc(t('deleteAccount'))}</button>
      <div style="flex:1"></div>
      <button type="button" class="btn" id="err-close">${esc(t('close'))}</button>
      <button type="button" class="btn btn-primary" id="err-retry">${esc(t('syncNow'))}</button>
    `;
    $('#err-close').onclick = closeModal;
    $('#err-retry').onclick = () => { closeModal(); syncAccount(acc.id); };
    $('#err-del').onclick = async () => {
      if (!confirm(`确定移除账号 ${acc.email} 吗？`)) return;
      await api(`/api/accounts/${acc.id}`, { method: 'DELETE' });
      closeModal();
      await refreshBootstrap();
      if (state.view.scope === 'account' && state.view.id === acc.id) selectView('all', '', t('allInboxes'));
      else await loadMessages();
    };
  }

  async function copyText(text, successMsg) {
    try {
      await navigator.clipboard.writeText(text);
      toast(successMsg, 'success');
    } catch {
      const ta = document.createElement('textarea');
      ta.value = text; ta.style.position = 'fixed'; ta.style.opacity = '0';
      document.body.appendChild(ta); ta.select();
      try { document.execCommand('copy'); toast(successMsg, 'success'); }
      catch { toast('复制失败', 'error'); }
      ta.remove();
    }
  }

  async function api(path, opts = {}) {
    const res = await fetch(path, {
      headers: { 'Content-Type': 'application/json', ...(opts.headers || {}) },
      ...opts,
    });
    const text = await res.text();
    let data = null;
    try { data = text ? JSON.parse(text) : null; } catch { data = text; }
    if (!res.ok) throw new Error((data && data.error) || `HTTP ${res.status}`);
    return data;
  }

  // ==================== Theme, Scale & Layout ====================
  function isDarkResolved(theme) {
    if (theme === 'dark') return true;
    if (theme === 'light') return false;
    return window.matchMedia && window.matchMedia('(prefers-color-scheme: dark)').matches;
  }

  function applyVisualSettings() {
    const s = state.settings;
    const isDark = isDarkResolved(s.theme);
    document.documentElement.classList.toggle('dark', isDark);
    document.documentElement.dataset.scale = s.uiScale || 'medium';
    document.documentElement.dataset.density = s.listDensity || 'comfortable';
    document.documentElement.classList.toggle('hide-avatars', !s.showAvatars);
    document.documentElement.style.setProperty('--sidebar-w', `${s.sidebarWidth || 248}px`);
    document.documentElement.style.setProperty('--list-w', `${s.listWidth || 340}px`);
    $('#theme-quick-use').setAttribute('href', isDark ? '#ic-sun' : '#ic-moon');
    if (window.ipc && typeof window.ipc.postMessage === 'function') {
      window.ipc.postMessage(isDark ? 'theme:dark' : 'theme:light');
    }
    applyStaticI18n();
  }

  function applyStaticI18n() {
    document.documentElement.lang = state.settings.language || 'zh-CN';
    document.querySelectorAll('[data-i18n]').forEach((el) => {
      el.textContent = t(el.dataset.i18n);
    });
    $('#search-input').placeholder = t('searchPlaceholder');
    if (state.view.scope === 'all') $('#list-title').textContent = t('allInboxes');
    updateSyncFooter();
  }

  function updateSyncFooter() {
    const isSyncing = state.syncing.size > 0;
    $('#sync-foot-icon').classList.toggle('spin', isSyncing);
    $('#list-sync-icon').classList.toggle('spin', isSyncing);
    if (isSyncing) {
      $('#sync-foot-text').textContent = t('syncingLabel');
      return;
    }
    const maxTs = state.accounts.reduce((mx, a) => Math.max(mx, Number(a.lastSyncAt || 0)), 0);
    if (!maxTs) {
      $('#sync-foot-text').textContent = t('syncAllLabel');
      return;
    }
    const diffSec = Math.max(0, Math.floor(Date.now() / 1000) - maxTs);
    if (diffSec < 60) $('#sync-foot-text').textContent = t('justSynced');
    else if (diffSec < 3600) $('#sync-foot-text').textContent = t('minsAgoSynced', { n: Math.floor(diffSec / 60) });
    else $('#sync-foot-text').textContent = t('hoursAgoSynced', { n: Math.floor(diffSec / 3600) });
  }

  // ==================== Provider Icon Helpers ====================
  function providerIconSvg(provider, size = 16) {
    if (provider === 'google') {
      return `<svg width="${size}" height="${size}" viewBox="-1.5 -1.5 27 27" shape-rendering="geometricPrecision" aria-hidden="true" style="display:block;flex-shrink:0;overflow:visible"><path fill="#4285F4" d="M23.74 12.27c0-.85-.08-1.68-.22-2.48H12v4.69h6.58a5.62 5.62 0 0 1-2.44 3.69v3.06h3.95c2.31-2.13 3.65-5.26 3.65-8.96z"/><path fill="#34A853" d="M12 24c3.3 0 6.07-1.09 8.09-2.97l-3.95-3.06c-1.09.73-2.5 1.17-4.14 1.17-3.18 0-5.88-2.15-6.84-5.04H1.08v3.16A12 12 0 0 0 12 24z"/><path fill="#FBBC05" d="M5.16 14.1A7.2 7.2 0 0 1 4.78 12c0-.73.13-1.44.38-2.1V6.74H1.08A12 12 0 0 0 0 12c0 1.94.46 3.77 1.08 5.26l4.08-3.16z"/><path fill="#EA4335" d="M12 4.75c1.8 0 3.41.62 4.68 1.83l3.51-3.51C18.06 1.19 15.3 0 12 0A12 12 0 0 0 1.08 6.74L5.16 9.9c.96-2.89 3.66-5.15 6.84-5.15z"/></svg>`;
    }
    if (provider === 'microsoft') {
      return `<svg width="${size}" height="${size}" viewBox="-1 -1 26 26" aria-hidden="true" style="display:block;flex-shrink:0;overflow:visible"><rect x="1" y="1" width="10" height="10" fill="#F25022"/><rect x="13" y="1" width="10" height="10" fill="#7FBA00"/><rect x="1" y="13" width="10" height="10" fill="#00A4EF"/><rect x="13" y="13" width="10" height="10" fill="#FFB900"/></svg>`;
    }
    return `<svg class="ic" width="${size}" height="${size}" style="color:var(--accent);display:block;flex-shrink:0;overflow:visible"><use href="#ic-mail-cog"/></svg>`;
  }

  function inferAccountProvider(acc) {
    const p = String(acc?.oauthProvider || acc?.provider || '').toLowerCase();
    if (p.includes('google')) return 'google';
    if (p.includes('microsoft')) return 'microsoft';
    const email = String(acc?.email || '').toLowerCase();
    const host = String(acc?.imapHost || '').toLowerCase();
    if (email.endsWith('@gmail.com') || email.endsWith('@googlemail.com') || host.includes('gmail.com')) return 'google';
    if (/@(outlook|hotmail|live)\./.test(email) || host.includes('office365.com') || host.includes('outlook.')) return 'microsoft';
    return 'imap';
  }

  // ==================== Account Display Helpers ====================
  function accountDisplay(acc, catName = '') {
    const email = acc.email || '';
    const localPart = email.split('@')[0] || email;
    const alias = (acc.name || '').trim();
    const sameAsCat = catName && alias.toLowerCase() === catName.trim().toLowerCase();
    const primary = (!alias || alias.toLowerCase() === localPart.toLowerCase() || sameAsCat) ? localPart : alias;
    return { primary, secondary: email };
  }

  function avatarColor(str) {
    let h = 0;
    for (let i = 0; i < (str || '').length; i++) h = str.charCodeAt(i) + ((h << 5) - h);
    return COLORS[Math.abs(h) % COLORS.length];
  }

  function initials(name, email) {
    const base = (name || email || '?').trim();
    const parts = base.split(/\s+/).filter(Boolean);
    if (parts.length >= 2) return (parts[0][0] + parts[1][0]).toUpperCase();
    return base.slice(0, 2).toUpperCase();
  }

  function formatDate(ts) {
    if (!ts) return '';
    const d = new Date(ts * 1000);
    const now = new Date();
    const sameDay = d.toDateString() === now.toDateString();
    if (sameDay) return d.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });
    const sameYear = d.getFullYear() === now.getFullYear();
    if (sameYear) return d.toLocaleDateString([], { month: 'short', day: 'numeric' });
    return d.toLocaleDateString([], { year: 'numeric', month: '2-digit', day: '2-digit' });
  }

  function folderIconId(type) {
    switch (type) {
      case 'inbox': return 'ic-inbox';
      case 'sent': return 'ic-send';
      case 'drafts': return 'ic-file';
      case 'archive': return 'ic-archive';
      case 'trash': return 'ic-trash';
      case 'spam': return 'ic-alert';
      case 'starred': return 'ic-star';
      default: return 'ic-folder';
    }
  }

  function accountInboxUnread(accId) {
    const inbox = state.folders.find((f) => f.accountId === accId && f.folderType === 'inbox');
    return inbox ? inbox.unreadCount : 0;
  }

  // ==================== Sidebar + Drag-and-Drop ====================
  function renderSidebar() {
    const totalUnread = state.accounts.reduce((sum, a) => sum + accountInboxUnread(a.id), 0);
    const allBadge = $('#badge-all-unread');
    allBadge.textContent = totalUnread;
    allBadge.classList.toggle('hidden', totalUnread === 0);
    $('#btn-all-inbox').classList.toggle('active', state.view.scope === 'all');

    const catWrap = $('#categories-container');
    catWrap.innerHTML = '';

    if (state.categories.length > 0) {
      const headRow = document.createElement('div');
      headRow.className = 'section-head-row';
      headRow.innerHTML = `
        <span class="section-label">${esc(t('groupsLabel'))}<span class="section-count">${state.categories.length}</span></span>
        <button type="button" class="section-add-btn" title="${esc(t('newCategory'))}">
          <svg class="ic" width="12" height="12"><use href="#ic-plus"/></svg>
        </button>
      `;
      headRow.querySelector('.section-add-btn').onclick = () => openNewCategoryModal();
      catWrap.appendChild(headRow);
    }

    const draggedAcc = state.draggingAccountId
      ? state.accounts.find((a) => a.id === state.draggingAccountId)
      : null;

    for (const cat of state.categories) {
      const catAccs = state.accounts.filter((a) => a.categoryId === cat.id);
      const catUnread = catAccs.reduce((sum, a) => sum + accountInboxUnread(a.id), 0);
      const isSelected = state.view.scope === 'category' && state.view.id === cat.id;
      const isEligibleDrop = draggedAcc && effectiveCatId(draggedAcc) !== cat.id;

      const groupEl = document.createElement('div');
      groupEl.className = `cat-group${isEligibleDrop ? ' drop-eligible' : ''}`;
      groupEl.dataset.categoryId = cat.id;
      bindCategoryDropZone(groupEl, cat);

      const header = document.createElement('div');
      header.className = `cat-header ${isSelected ? 'active' : ''}`;
      header.style.setProperty('--item-accent', cat.color || '#3B6CF5');
      header.draggable = true;
      header.addEventListener('dragstart', (e) => {
        e.stopPropagation();
        state.draggingCategoryId = cat.id;
        state.draggingAccountId = null;
        groupEl.classList.add('dragging');
        if (e.dataTransfer) {
          e.dataTransfer.effectAllowed = 'move';
          e.dataTransfer.setData('application/x-joelmail-category', cat.id);
          e.dataTransfer.setData('text/plain', cat.name);
        }
      });
      header.addEventListener('dragend', () => {
        state.draggingCategoryId = null;
        groupEl.classList.remove('dragging');
        clearDropIndicators();
        renderSidebar();
      });
      header.innerHTML = `
        <button type="button" class="chev-btn${cat.expanded ? ' open' : ''}" data-act="toggle" aria-label="展开或折叠">
          <svg class="ic" width="12" height="12"><use href="#ic-chev-right"/></svg>
        </button>
        <button type="button" class="cat-main" data-act="select">
          <span class="dot" style="background:${esc(cat.color || '#3B6CF5')}"></span>
          <span class="cat-title">${esc(cat.name)}</span>
          <span class="cat-count">${catAccs.length}</span>
        </button>
        <div class="right-slot">
          ${catUnread > 0 ? `<span class="badge slot-badge ${isSelected ? 'badge-accent' : ''}">${catUnread}</span>` : ''}
          <div class="hover-actions">
            <button type="button" class="icon-btn" data-act="add" title="${esc(t('addHere'))}">
              <svg class="ic" width="13" height="13"><use href="#ic-plus"/></svg>
            </button>
            <button type="button" class="icon-btn" data-act="menu" title="${esc(t('editCat'))}">
              <svg class="ic" width="13" height="13"><use href="#ic-more"/></svg>
            </button>
          </div>
        </div>
      `;
      header.querySelector('[data-act="toggle"]').onclick = async (e) => {
        e.stopPropagation();
        cat.expanded = !cat.expanded;
        renderSidebar();
        await api(`/api/categories/${cat.id}`, { method: 'PATCH', body: JSON.stringify({ expanded: cat.expanded }) }).catch(() => {});
      };
      header.querySelector('[data-act="select"]').onclick = () => selectView('category', cat.id, cat.name);
      header.querySelector('[data-act="add"]').onclick = (e) => { e.stopPropagation(); openAddAccountModal(cat.id); };
      header.querySelector('[data-act="menu"]').onclick = (e) => { e.stopPropagation(); showCategoryMenu(cat, e.currentTarget, header); };
      header.oncontextmenu = (e) => { e.preventDefault(); showCategoryMenu(cat, { x: e.clientX, y: e.clientY }, header); };
      groupEl.appendChild(header);

      if (cat.expanded) {
        const children = document.createElement('div');
        children.className = 'cat-children';
        if (catAccs.length === 0) {
          const emptyBtn = document.createElement('button');
          emptyBtn.type = 'button';
          emptyBtn.className = 'empty-cat-drop';
          emptyBtn.innerHTML = `<svg class="ic" width="13" height="13"><use href="#ic-plus"/></svg><span>${esc(t('emptyCatHint'))}</span>`;
          emptyBtn.onclick = () => openAddAccountModal(cat.id);
          children.appendChild(emptyBtn);
        } else {
          for (const acc of catAccs) children.appendChild(buildAccountNode(acc, cat));
        }
        groupEl.appendChild(children);
      }

      catWrap.appendChild(groupEl);
    }

    // Uncategorized / "未分类" dropzone (drop listener bound ONCE in bindEvents!)
    const uncatZone = $('#uncat-container');
    uncatZone.innerHTML = '';
    uncatZone.classList.toggle('has-categories', state.categories.length > 0);
    const uncatAccs = state.accounts.filter((a) => !a.categoryId || !state.categories.some((c) => c.id === a.categoryId));
    const showLabel = state.categories.length > 0 && (uncatAccs.length > 0 || (draggedAcc && draggedAcc.categoryId));
    if (showLabel) {
      const headRow = document.createElement('div');
      headRow.className = 'section-head-row';
      headRow.innerHTML = `<span class="section-label">${esc(t('otherAccounts'))}<span class="section-count">${uncatAccs.length}</span></span>`;
      uncatZone.appendChild(headRow);
    }
    if (draggedAcc && draggedAcc.categoryId) {
      uncatZone.classList.add('drop-hint');
      const banner = document.createElement('div');
      banner.className = 'uncat-drop-banner';
      banner.textContent = t('dropToUncat');
      uncatZone.appendChild(banner);
    } else {
      uncatZone.classList.remove('drop-hint');
      uncatZone.classList.remove('drop-target-active');
    }
    for (const acc of uncatAccs) uncatZone.appendChild(buildAccountNode(acc, null));
  }

  function buildAccountNode(acc, cat) {
    const wrap = document.createElement('div');
    const catName = cat ? cat.name : '';
    const disp = accountDisplay(acc, catName);
    const unread = accountInboxUnread(acc.id);
    const isSyncing = state.syncing.has(acc.id);
    const isExpanded = !!state.expandedAccounts[acc.id];
    const isSelected = state.view.scope === 'account' && state.view.id === acc.id;

    const row = document.createElement('div');
    row.className = `acc-row ${isSelected ? 'active' : ''}`;
    if (cat && cat.color) row.style.setProperty('--item-accent', cat.color);
    row.draggable = true;
    row.dataset.accountId = acc.id;
    row.innerHTML = `
      <span class="drag-grip" aria-hidden="true"><svg width="8" height="12"><use href="#ic-grip"/></svg></span>
      <button type="button" class="chev-btn${isExpanded ? ' open' : ''}" data-act="toggle" aria-label="展开文件夹">
        <svg class="ic" width="11" height="11"><use href="#ic-chev-right"/></svg>
      </button>
      <button type="button" class="acc-main" data-act="select" title="${esc(acc.email)}">
        <span class="acc-provider-badge">${providerIconSvg(inferAccountProvider(acc), 16)}</span>
        <div class="acc-texts">
          <span class="acc-name">${esc(disp.primary)}</span>
          <span class="acc-email">${esc(disp.secondary)}</span>
        </div>
      </button>
      <div class="right-slot">
        ${isSyncing ? `<svg class="ic spin slot-badge" width="13" height="13" style="color:var(--muted)"><use href="#ic-sync"/></svg>`
          : acc.lastError ? `<button type="button" class="err-badge-btn slot-badge" data-act="error" title="${esc(t('viewError'))}"><svg class="ic" width="13" height="13"><use href="#ic-alert"/></svg></button>`
          : unread > 0 ? `<span class="badge slot-badge ${isSelected ? 'badge-accent' : ''}">${unread}</span>` : ''}
        <div class="hover-actions">
          <button type="button" class="icon-btn" data-act="menu" title="${esc(t('editAccount'))}">
            <svg class="ic" width="13" height="13"><use href="#ic-more"/></svg>
          </button>
        </div>
      </div>
    `;

    // Drag source
    row.addEventListener('dragstart', (e) => {
      e.stopPropagation();
      state.draggingAccountId = acc.id;
      state.draggingCategoryId = null;
      document.body.classList.add('is-dragging-account');
      row.classList.add('dragging');
      if (e.dataTransfer) {
        e.dataTransfer.effectAllowed = 'move';
        e.dataTransfer.setData('application/x-joelmail-account', acc.id);
        e.dataTransfer.setData('text/plain', acc.email);
      }
      requestAnimationFrame(() => {
        document.querySelectorAll('.cat-group').forEach((g) => {
          g.classList.toggle('drop-eligible', g.dataset.categoryId !== effectiveCatId(acc));
        });
        renderUncatDropState();
      });
    });
    row.addEventListener('dragend', () => {
      clearAllDragTimers();
      clearDropIndicators();
      state.draggingAccountId = null;
      document.body.classList.remove('is-dragging-account');
      row.classList.remove('dragging');
      document.querySelectorAll('.drop-target-active, .drop-eligible').forEach((n) => {
        n.classList.remove('drop-target-active', 'drop-eligible');
      });
      renderSidebar();
    });

    // Drop target on individual account row (same-group reorder & cross-group exact insertion)
    const rowTargetCatId = cat ? cat.id : '';
    const computeRowDropPos = (ev) => {
      const rect = row.getBoundingClientRect();
      return (ev.clientY - rect.top) < (rect.height / 2) ? 'before' : 'after';
    };
    const isNoOpAccountDrop = (dId, targetCid, targetAid, pos) => {
      if (!dId) return false;
      const dAcc = state.accounts.find((a) => a.id === dId);
      if (!dAcc || effectiveCatId(dAcc) !== targetCid) return false;
      const beforeIds = state.accounts.filter((a) => effectiveCatId(a) === targetCid).map((a) => a.id);
      const siblings = beforeIds.filter((id) => id !== dId);
      const idx = siblings.indexOf(targetAid);
      const insertAt = idx >= 0 ? (pos === 'before' ? idx : idx + 1) : siblings.length;
      const nextIds = [...siblings.slice(0, insertAt), dId, ...siblings.slice(insertAt)];
      return beforeIds.length === nextIds.length && beforeIds.every((id, i) => id === nextIds[i]);
    };
    const handleRowDragHover = (e) => {
      if (!isAccountDrag(e)) return;
      const draggedId = state.draggingAccountId;
      if (draggedId === acc.id) {
        e.stopPropagation();
        return;
      }
      e.preventDefault();
      e.stopPropagation();
      if (e.dataTransfer) e.dataTransfer.dropEffect = 'move';
      const pos = computeRowDropPos(e);
      clearDropIndicators();
      const draggedObj = draggedId ? state.accounts.find((a) => a.id === draggedId) : null;
      if (draggedObj && effectiveCatId(draggedObj) === rowTargetCatId) {
        document.querySelectorAll('.drop-target-active').forEach((n) => n.classList.remove('drop-target-active'));
      }
      if (!isNoOpAccountDrop(draggedId, rowTargetCatId, acc.id, pos)) {
        row.classList.add(pos === 'before' ? 'drop-before' : 'drop-after');
      }
    };
    row.addEventListener('dragenter', handleRowDragHover);
    row.addEventListener('dragover', handleRowDragHover);
    row.addEventListener('dragleave', (e) => {
      if (!isAccountDrag(e)) return;
      if (!row.contains(e.relatedTarget)) {
        row.classList.remove('drop-before', 'drop-after');
      }
    });
    row.addEventListener('drop', async (e) => {
      if (!isAccountDrag(e)) return;
      e.preventDefault();
      e.stopPropagation();
      const pos = row.classList.contains('drop-before') ? 'before'
        : (row.classList.contains('drop-after') ? 'after' : computeRowDropPos(e));
      clearDropIndicators();
      document.querySelectorAll('.drop-target-active').forEach((n) => n.classList.remove('drop-target-active'));
      const draggedAccId = (e.dataTransfer && e.dataTransfer.getData('application/x-joelmail-account')) || state.draggingAccountId;
      if (!draggedAccId || draggedAccId === acc.id) return;
      await reorderOrMoveAccount(draggedAccId, rowTargetCatId, acc.id, pos);
    });

    row.querySelector('[data-act="toggle"]').onclick = (e) => {
      e.stopPropagation();
      state.expandedAccounts[acc.id] = !isExpanded;
      localStorage.setItem('jmr.expandedAccs', JSON.stringify(state.expandedAccounts));
      renderSidebar();
    };
    row.querySelector('[data-act="select"]').onclick = () => selectView('account', acc.id, disp.primary);
    const errBtn = row.querySelector('[data-act="error"]');
    if (errBtn) errBtn.onclick = (e) => { e.stopPropagation(); openAccountErrorModal(acc); };
    row.querySelector('[data-act="menu"]').onclick = (e) => { e.stopPropagation(); showAccountMenu(acc, e.currentTarget, row); };
    row.oncontextmenu = (e) => { e.preventDefault(); showAccountMenu(acc, { x: e.clientX, y: e.clientY }, row); };
    wrap.appendChild(row);

    if (isExpanded) {
      const sub = document.createElement('div');
      sub.className = 'subfolders';
      const accFolders = state.folders.filter((f) => f.accountId === acc.id);
      for (const f of accFolders) {
        const btn = document.createElement('button');
        btn.type = 'button';
        btn.className = `folder-row ${state.view.scope === 'folder' && state.view.id === f.id ? 'active' : ''}`;
        btn.innerHTML = `
          <span class="nav-left"><svg class="ic" width="13" height="13"><use href="#${folderIconId(f.folderType)}"/></svg><span>${esc(f.name)}</span></span>
          ${f.unreadCount > 0 ? `<span class="badge">${f.unreadCount}</span>` : ''}
        `;
        btn.onclick = () => selectView('folder', f.id, `${disp.primary} · ${f.name}`);
        sub.appendChild(btn);
      }
      wrap.appendChild(sub);
    }
    return wrap;
  }

  function renderUncatDropState() {
    const uncatZone = $('#uncat-container');
    if (!state.draggingAccountId) return;
    const dragged = state.accounts.find((a) => a.id === state.draggingAccountId);
    if (dragged && dragged.categoryId && !uncatZone.querySelector('.uncat-drop-banner')) {
      uncatZone.classList.add('drop-hint');
      let headRow = uncatZone.querySelector('.section-head-row');
      if (!headRow) {
        headRow = document.createElement('div');
        headRow.className = 'section-head-row';
        const cnt = state.accounts.filter((a) => !a.categoryId || !state.categories.some((c) => c.id === a.categoryId)).length;
        headRow.innerHTML = `<span class="section-label">${esc(t('otherAccounts'))}<span class="section-count">${cnt}</span></span>`;
        uncatZone.prepend(headRow);
      }
      const banner = document.createElement('div');
      banner.className = 'uncat-drop-banner';
      banner.textContent = t('dropToUncat');
      headRow.after(banner);
    }
  }

  function effectiveCatId(acc) {
    return acc && acc.categoryId && state.categories.some((c) => c.id === acc.categoryId) ? acc.categoryId : '';
  }

  function clearDropIndicators() {
    document.querySelectorAll('.drop-before, .drop-after').forEach((n) => {
      n.classList.remove('drop-before', 'drop-after');
    });
  }

  function isCategoryDrag(e) {
    return !!state.draggingCategoryId || (e.dataTransfer && Array.from(e.dataTransfer.types || []).includes('application/x-joelmail-category'));
  }

  function isAccountDrag(e) {
    if (state.draggingCategoryId) return false;
    return !!state.draggingAccountId || (e.dataTransfer && Array.from(e.dataTransfer.types || []).includes('application/x-joelmail-account'));
  }

  function bindCategoryDropZone(el, cat) {
    let dragDepth = 0;
    const canDropHere = () => {
      const dragged = state.draggingAccountId ? state.accounts.find((a) => a.id === state.draggingAccountId) : null;
      return !dragged || effectiveCatId(dragged) !== cat.id;
    };
    const computeCatPos = (ev) => {
      const rect = el.getBoundingClientRect();
      return (ev.clientY - rect.top) < (rect.height / 2) ? 'before' : 'after';
    };
    const isNoOpCatDrop = (dCatId, targetCatId, pos) => {
      if (!dCatId || dCatId === targetCatId) return true;
      const beforeIds = state.categories.map((c) => c.id);
      const siblings = beforeIds.filter((id) => id !== dCatId);
      const idx = siblings.indexOf(targetCatId);
      const insertAt = idx >= 0 ? (pos === 'before' ? idx : idx + 1) : siblings.length;
      const nextIds = [...siblings.slice(0, insertAt), dCatId, ...siblings.slice(insertAt)];
      return beforeIds.length === nextIds.length && beforeIds.every((id, i) => id === nextIds[i]);
    };
    el.addEventListener('dragenter', (e) => {
      if (isCategoryDrag(e)) {
        if (state.draggingCategoryId === cat.id) return;
        e.preventDefault();
        if (e.dataTransfer) e.dataTransfer.dropEffect = 'move';
        const pos = computeCatPos(e);
        clearDropIndicators();
        if (!isNoOpCatDrop(state.draggingCategoryId, cat.id, pos)) {
          el.classList.add(pos === 'before' ? 'drop-before' : 'drop-after');
        }
        return;
      }
      if (!isAccountDrag(e) || !canDropHere()) return;
      e.preventDefault();
      dragDepth++;
      el.classList.add('drop-target-active');
      if (!cat.expanded && !hoverExpandTimers.has(cat.id)) {
        const tid = setTimeout(() => {
          hoverExpandTimers.delete(cat.id);
          if (!state.draggingAccountId) return;
          cat.expanded = true;
          api(`/api/categories/${cat.id}`, { method: 'PATCH', body: JSON.stringify({ expanded: true }) }).catch(() => {});
          renderSidebar();
        }, 520);
        hoverExpandTimers.set(cat.id, tid);
      }
    });
    el.addEventListener('dragover', (e) => {
      if (isCategoryDrag(e)) {
        if (state.draggingCategoryId === cat.id) return;
        e.preventDefault();
        if (e.dataTransfer) e.dataTransfer.dropEffect = 'move';
        const pos = computeCatPos(e);
        clearDropIndicators();
        if (!isNoOpCatDrop(state.draggingCategoryId, cat.id, pos)) {
          el.classList.add(pos === 'before' ? 'drop-before' : 'drop-after');
        }
        return;
      }
      if (!isAccountDrag(e) || !canDropHere()) return;
      e.preventDefault();
      if (e.dataTransfer) e.dataTransfer.dropEffect = 'move';
      el.classList.add('drop-target-active');
    });
    el.addEventListener('dragleave', (e) => {
      if (isCategoryDrag(e)) {
        if (!el.contains(e.relatedTarget)) el.classList.remove('drop-before', 'drop-after');
        return;
      }
      if (!isAccountDrag(e)) return;
      dragDepth = Math.max(0, dragDepth - 1);
      if (dragDepth === 0 || !el.contains(e.relatedTarget)) {
        dragDepth = 0;
        el.classList.remove('drop-target-active');
        if (hoverExpandTimers.has(cat.id)) {
          clearTimeout(hoverExpandTimers.get(cat.id));
          hoverExpandTimers.delete(cat.id);
        }
      }
    });
    el.addEventListener('drop', async (e) => {
      if (isCategoryDrag(e)) {
        e.preventDefault();
        e.stopPropagation();
        const pos = el.classList.contains('drop-before') ? 'before'
          : (el.classList.contains('drop-after') ? 'after' : computeCatPos(e));
        clearDropIndicators();
        const draggedCatId = (e.dataTransfer && e.dataTransfer.getData('application/x-joelmail-category')) || state.draggingCategoryId;
        if (!draggedCatId || draggedCatId === cat.id) return;
        await reorderCategory(draggedCatId, cat.id, pos);
        return;
      }
      if (!isAccountDrag(e)) return;
      e.preventDefault();
      dragDepth = 0;
      el.classList.remove('drop-target-active');
      if (hoverExpandTimers.has(cat.id)) {
        clearTimeout(hoverExpandTimers.get(cat.id));
        hoverExpandTimers.delete(cat.id);
      }
      const accId = (e.dataTransfer && e.dataTransfer.getData('application/x-joelmail-account')) || state.draggingAccountId;
      if (!accId) return;
      await moveAccountToCategory(accId, cat.id);
    });
  }

  let uncatDragDepth = 0;
  function bindUncatDropZone(el) {
    if (!el || el.dataset.dropBound === '1') return;
    el.dataset.dropBound = '1';
    const canDropUncat = () => {
      const dragged = state.draggingAccountId ? state.accounts.find((a) => a.id === state.draggingAccountId) : null;
      return !dragged || !!effectiveCatId(dragged);
    };
    el.addEventListener('dragenter', (e) => {
      if (!isAccountDrag(e) || !canDropUncat()) return;
      e.preventDefault();
      uncatDragDepth++;
      el.classList.add('drop-target-active');
    });
    el.addEventListener('dragover', (e) => {
      if (!isAccountDrag(e) || !canDropUncat()) return;
      e.preventDefault();
      if (e.dataTransfer) e.dataTransfer.dropEffect = 'move';
      el.classList.add('drop-target-active');
    });
    el.addEventListener('dragleave', (e) => {
      if (!isAccountDrag(e)) return;
      uncatDragDepth = Math.max(0, uncatDragDepth - 1);
      if (uncatDragDepth === 0 || !el.contains(e.relatedTarget)) {
        uncatDragDepth = 0;
        el.classList.remove('drop-target-active');
      }
    });
    el.addEventListener('drop', async (e) => {
      if (!isAccountDrag(e)) return;
      e.preventDefault();
      uncatDragDepth = 0;
      el.classList.remove('drop-target-active');
      const accId = (e.dataTransfer && e.dataTransfer.getData('application/x-joelmail-account')) || state.draggingAccountId;
      if (!accId) return;
      await moveAccountToCategory(accId, '');
    });
  }

  async function reorderCategory(draggedCatId, targetCatId, position = 'after') {
    if (!draggedCatId || draggedCatId === targetCatId) return;
    const beforeIds = state.categories.map((c) => c.id);
    const siblings = beforeIds.filter((id) => id !== draggedCatId);
    const idx = siblings.indexOf(targetCatId);
    const insertAt = idx >= 0 ? (position === 'before' ? idx : idx + 1) : siblings.length;
    const nextIds = [...siblings.slice(0, insertAt), draggedCatId, ...siblings.slice(insertAt)];
    if (beforeIds.length === nextIds.length && beforeIds.every((id, i) => id === nextIds[i])) return;

    const byId = new Map(state.categories.map((c) => [c.id, c]));
    state.categories = nextIds.map((id, i) => {
      const c = byId.get(id);
      if (c) c.orderIndex = i;
      return c;
    }).filter(Boolean);
    renderSidebar();

    try {
      await api('/api/categories/reorder', {
        method: 'PUT',
        body: JSON.stringify({ orderedIds: nextIds }),
      });
    } catch (err) {
      toast(err.message, 'error');
      await refreshBootstrap(true);
    }
  }

  async function reorderOrMoveAccount(accountId, targetCategoryId, targetAccountId = null, position = 'end') {
    const acc = state.accounts.find((a) => a.id === accountId);
    if (!acc) return;
    const prevCatId = effectiveCatId(acc);
    const nextCatId = targetCategoryId || '';
    const beforeIds = state.accounts.filter((a) => effectiveCatId(a) === nextCatId).map((a) => a.id);
    const siblings = beforeIds.filter((id) => id !== accountId);
    let insertAt = siblings.length;
    if (targetAccountId) {
      const idx = siblings.indexOf(targetAccountId);
      insertAt = idx >= 0 ? (position === 'before' ? idx : idx + 1) : siblings.length;
    }
    const nextIds = [...siblings.slice(0, insertAt), accountId, ...siblings.slice(insertAt)];
    if (prevCatId === nextCatId && beforeIds.length === nextIds.length && beforeIds.every((id, i) => id === nextIds[i])) {
      return;
    }
    if (movingAccounts.has(accountId)) return;
    movingAccounts.add(accountId);

    // Optimistic local update
    acc.categoryId = nextCatId;
    const rank = new Map(nextIds.map((id, i) => [id, i]));
    for (const a of state.accounts) {
      if (rank.has(a.id)) a.orderIndex = rank.get(a.id);
    }
    state.accounts.sort((a, b) => ((a.orderIndex ?? 0) - (b.orderIndex ?? 0)) || ((a.createdAt || 0) - (b.createdAt || 0)));
    renderSidebar();

    try {
      await api('/api/accounts/reorder', {
        method: 'PUT',
        body: JSON.stringify({ categoryId: nextCatId, orderedIds: nextIds }),
      });
      if (prevCatId !== nextCatId) {
        if (nextCatId) {
          const cat = state.categories.find((c) => c.id === nextCatId);
          if (cat && !cat.expanded) {
            cat.expanded = true;
            api(`/api/categories/${cat.id}`, { method: 'PATCH', body: JSON.stringify({ expanded: true }) }).catch(() => {});
          }
          toast(t('movedCatToast', { name: cat ? cat.name : '' }), 'success');
        } else {
          toast(t('uncatToast'), 'success');
        }
        renderSidebar();
        if (state.view.scope === 'category') await loadMessages();
      }
    } catch (err) {
      toast(err.message, 'error');
      await refreshBootstrap(true);
    } finally {
      movingAccounts.delete(accountId);
    }
  }

  async function moveAccountToCategory(accountId, categoryId) {
    return reorderOrMoveAccount(accountId, categoryId, null, 'end');
  }

  // ==================== Context Menus ====================
  function hideCtxMenu() {
    $('#ctx-menu').classList.add('hidden');
    $('#ctx-menu').innerHTML = '';
    document.querySelectorAll('.menu-open').forEach((n) => n.classList.remove('menu-open'));
  }

  function openCtxMenu(anchor, items, ownerEl = null) {
    hideCtxMenu();
    if (ownerEl) ownerEl.classList.add('menu-open');
    const menu = $('#ctx-menu');
    menu.innerHTML = '';
    for (const item of items) {
      if (item.sep) { const s = document.createElement('div'); s.className = 'ctx-sep'; menu.appendChild(s); continue; }
      if (item.labelOnly) { const l = document.createElement('div'); l.className = 'ctx-label'; l.textContent = item.labelOnly; menu.appendChild(l); continue; }
      const btn = document.createElement('button');
      btn.type = 'button';
      btn.className = `ctx-item ${item.danger ? 'danger' : ''}`;
      const lead = item.dotColor
        ? `<span class="dot" style="background:${esc(item.dotColor)}"></span>`
        : (item.icon ? `<svg class="ic" width="14" height="14"><use href="#${item.icon}"/></svg>` : '');
      const trail = item.checked ? `<svg class="ic ctx-check" width="13" height="13"><use href="#ic-check"/></svg>` : '';
      btn.innerHTML = `${lead}<span style="flex:1;overflow:hidden;text-overflow:ellipsis;white-space:nowrap">${esc(item.label)}</span>${trail}`;
      btn.onclick = () => { hideCtxMenu(); item.onClick(); };
      menu.appendChild(btn);
    }
    menu.classList.remove('hidden');
    const rect = anchor instanceof Element ? anchor.getBoundingClientRect() : { left: anchor.x, bottom: anchor.y };
    const x = Math.min(rect.left, window.innerWidth - menu.offsetWidth - 12);
    const y = Math.min(rect.bottom + 4, window.innerHeight - menu.offsetHeight - 12);
    menu.style.left = `${Math.max(8, x)}px`;
    menu.style.top = `${Math.max(8, y)}px`;
  }

  function showAccountMenu(acc, anchor, ownerEl = null) {
    const items = [
      { icon: 'ic-copy', label: t('copyEmail'), onClick: () => copyText(acc.email, t('emailCopied', { email: acc.email })) },
      { icon: 'ic-sync', label: t('syncNow'), onClick: () => syncAccount(acc.id) },
      { icon: 'ic-check-all', label: t('markAllRead'), onClick: () => markAllRead('account', acc.id, accountDisplay(acc).primary) },
      { icon: 'ic-edit', label: t('editAccount'), onClick: () => openEditAccountModal(acc) },
    ];
    if (state.categories.length > 0) {
      items.push({ sep: true });
      items.push({ labelOnly: t('moveToCat') });
      items.push({ icon: 'ic-inbox', label: t('uncategorized'), checked: acc.categoryId === '', onClick: () => moveAccountToCategory(acc.id, '') });
      for (const cat of state.categories) {
        items.push({ dotColor: cat.color || '#3B6CF5', label: cat.name, checked: acc.categoryId === cat.id, onClick: () => moveAccountToCategory(acc.id, cat.id) });
      }
    }
    items.push({ sep: true });
    items.push({
      icon: 'ic-trash', label: t('deleteAccount'), danger: true,
      onClick: async () => {
        if (!confirm(`确定移除账号 ${acc.email} 吗？`)) return;
        await api(`/api/accounts/${acc.id}`, { method: 'DELETE' });
        await refreshBootstrap();
        if (state.view.scope === 'account' && state.view.id === acc.id) selectView('all', '', t('allInboxes'));
        else await loadMessages();
      },
    });
    openCtxMenu(anchor, items, ownerEl);
  }

  function showCategoryMenu(cat, anchor, ownerEl = null) {
    openCtxMenu(anchor, [
      { icon: 'ic-user-plus', label: t('addHere'), onClick: () => openAddAccountModal(cat.id) },
      { icon: 'ic-sync', label: t('syncCat'), onClick: async () => { await api(`/api/categories/${cat.id}/sync`, { method: 'POST' }); toast('已开始同步该分类'); } },
      { icon: 'ic-check-all', label: t('markAllRead'), onClick: () => markAllRead('category', cat.id, cat.name) },
      {
        icon: 'ic-edit', label: t('editCat'),
        onClick: () => openCategoryModal(cat),
      },
      { sep: true },
      {
        icon: 'ic-trash', label: t('deleteCat'), danger: true,
        onClick: async () => {
          if (!confirm(`确定删除分类「${cat.name}」？账号会移回「未分类」，不会被删除。`)) return;
          await api(`/api/categories/${cat.id}`, { method: 'DELETE' });
          toast(t('catDeleted', { name: cat.name }), 'success');
          if (state.view.scope === 'category' && state.view.id === cat.id) state.view = { scope: 'all', id: '', title: t('allInboxes') };
          await refreshBootstrap();
          await loadMessages();
        },
      },
    ], ownerEl);
  }

  // ==================== Message List & Reader ====================
  function scopeUnreadCount(scope, id) {
    if (scope === 'folder') {
      const f = state.folders.find((x) => x.id === id);
      return f ? Number(f.unreadCount || 0) : 0;
    }
    if (scope === 'account') return accountInboxUnread(id);
    if (scope === 'category') {
      return state.accounts
        .filter((a) => effectiveCatId(a) === id)
        .reduce((sum, a) => sum + accountInboxUnread(a.id), 0);
    }
    return state.accounts.reduce((sum, a) => sum + accountInboxUnread(a.id), 0);
  }

  function setFilter(nextFilter) {
    state.filter = nextFilter;
    state.keepInUnreadId = null;
    document.querySelectorAll('#filter-seg .seg-btn').forEach((x) => {
      x.classList.toggle('active', x.dataset.filter === nextFilter);
    });
  }

  function renderLimitBar() {
    const bar = $('#limit-bar');
    if (!bar) return;
    if (state.accounts.length === 0 || state.query) {
      bar.classList.add('hidden');
      bar.innerHTML = '';
      return;
    }
    bar.classList.remove('hidden');
    const defaultLimit = Number(state.settings.syncLimit) || 10;
    const presetLimits = [5, 10];
    if (!presetLimits.includes(defaultLimit)) presetLimits.push(defaultLimit);
    const metaText = state.showAllInView
      ? t('limitAllCompact', { total: state.total })
      : t('limitCountCompact', { shown: state.messages.length, total: state.total });
    bar.innerHTML = `
      <div class="limit-pills" aria-label="${esc(t('syncLimitLabel'))}">
        ${presetLimits.map((n) => `<button type="button" class="limit-pill ${!state.showAllInView && defaultLimit === n ? 'active' : ''}" data-lim="${n}">${esc(t('limitShort', { n }))}</button>`).join('')}
      </div>
      <span class="limit-meta">${esc(metaText)}</span>
      <div class="limit-actions">
        ${state.showAllInView ? `<button type="button" class="limit-collapse-btn" data-act="collapse">${esc(t('collapseShort'))}</button>` : ''}
        <button type="button" class="btn-refresh-all" data-act="refresh-all" title="${esc(t('refreshAll'))}">
          <svg class="ic" width="12" height="12"><use href="#ic-sync"/></svg>
          <span>${esc(t('refreshAll'))}</span>
        </button>
      </div>
    `;
    bar.querySelectorAll('[data-lim]').forEach((b) => {
      b.onclick = () => setQuickSyncLimit(Number(b.dataset.lim));
    });
    bar.querySelector('[data-act="refresh-all"]').onclick = refreshAllCurrentView;
    const colBtn = bar.querySelector('[data-act="collapse"]');
    if (colBtn) colBtn.onclick = () => { state.showAllInView = false; loadMessages(); };
  }

  async function setQuickSyncLimit(n) {
    state.settings.syncLimit = n;
    state.showAllInView = false;
    state.keepInUnreadId = null;
    if (state.filter === 'unread' && scopeUnreadCount(state.view.scope, state.view.id) === 0) {
      setFilter('all');
    }
    const listEl = $('#msg-list');
    if (listEl) listEl.scrollTop = 0;
    const loadPromise = loadMessages();
    pendingSettingsSave++;
    try {
      await api('/api/settings', { method: 'PUT', body: JSON.stringify(state.settings) });
    } catch (err) {
      toast(err.message, 'error');
    } finally {
      pendingSettingsSave = Math.max(0, pendingSettingsSave - 1);
    }
    await loadPromise;
  }

  async function refreshAllCurrentView() {
    if (state.accounts.length === 0) { openAddAccountModal(); return; }
    state.showAllInView = true;
    state.keepInUnreadId = null;
    if (state.filter === 'unread' && scopeUnreadCount(state.view.scope, state.view.id) === 0) {
      setFilter('all');
    }
    await loadMessages();
    const scope = state.view.scope;
    const id = state.view.id;
    if (scope === 'account' && id) {
      state.syncing.add(id);
      updateSyncFooter();
      renderSidebar();
      api(`/api/accounts/${id}/sync?full=true`, { method: 'POST' }).catch((e) => toast(e.message, 'error'));
    } else if (scope === 'category' && id) {
      state.accounts.filter((a) => effectiveCatId(a) === id).forEach((a) => state.syncing.add(a.id));
      updateSyncFooter();
      renderSidebar();
      api(`/api/categories/${id}/sync?full=true`, { method: 'POST' }).catch((e) => toast(e.message, 'error'));
    } else if (scope === 'folder' && id) {
      const f = state.folders.find((x) => x.id === id);
      if (f && f.accountId) {
        state.syncing.add(f.accountId);
        updateSyncFooter();
        renderSidebar();
        api(`/api/accounts/${f.accountId}/sync?full=true`, { method: 'POST' }).catch((e) => toast(e.message, 'error'));
      }
    } else {
      state.accounts.forEach((a) => state.syncing.add(a.id));
      updateSyncFooter();
      renderSidebar();
      api('/api/sync/all?full=true', { method: 'POST' }).catch((e) => toast(e.message, 'error'));
    }
    toast(t('refreshingAll'), 'info');
  }

  function markAllRead(scope, id, label) {
    const cnt = scopeUnreadCount(scope, id);
    if (cnt <= 0) {
      toast(t('noUnreadToMark'));
      return;
    }
    const targetName = label || t('allInboxes');
    openConfirmModal({
      title: t('confirmMarkAllTitle'),
      sub: targetName,
      message: t('markAllReadConfirm', { name: targetName, n: cnt }),
      confirmLabel: t('confirmMarkAllBtn'),
      onConfirm: async () => {
        try {
          const res = await api('/api/messages/mark-all-read', {
            method: 'POST',
            body: JSON.stringify({ scope, id: id || '' }),
          });
          if (state.activeDetail && !state.activeDetail.isRead) {
            const d = state.activeDetail;
            const dAcc = state.accounts.find((a) => a.id === d.accountId);
            const matches = scope === 'all'
              || (scope === 'folder' && d.folderId === id)
              || (scope === 'account' && d.accountId === id)
              || (scope === 'category' && dAcc && effectiveCatId(dAcc) === id);
            if (matches) {
              d.isRead = true;
              syncReaderActionButtons(d);
            }
          }
          if (state.filter === 'unread' && (scope === 'all' || (scope === state.view.scope && (id || '') === (state.view.id || '')))) {
            setFilter('all');
          }
          await refreshBootstrap(true);
          await loadMessages();
          toast(t('markAllReadDone', { n: res && typeof res.markedCount === 'number' ? res.markedCount : cnt }), 'success');
        } catch (err) {
          toast(err.message, 'error');
        }
      },
    });
  }

  async function selectView(scope, id, title) {
    state.view = { scope, id, title };
    state.showAllInView = false;
    state.keepInUnreadId = null;
    state.checkedIds.clear();
    if (state.filter === 'unread' && scopeUnreadCount(scope, id) === 0) {
      setFilter('all');
    }
    const listEl = $('#msg-list');
    if (listEl) listEl.scrollTop = 0;
    $('#list-title').textContent = scope === 'all' ? t('allInboxes') : title;
    renderSidebar();
    await loadMessages();
  }

  async function loadMessages() {
    const seq = ++msgLoadSeq;
    const defaultLimit = Number(state.settings.syncLimit) || 10;
    const reqLimit = (state.showAllInView || state.query) ? 200 : defaultLimit;
    const prevKeep = state.filter === 'unread' && state.keepInUnreadId
      ? state.messages.find((x) => x.id === state.keepInUnreadId) || null
      : null;
    const params = new URLSearchParams({
      scope: state.view.scope,
      id: state.view.id,
      filter: state.filter,
      sort: state.sort,
      q: state.query,
      limit: String(reqLimit),
    });
    try {
      const data = await api(`/api/messages?${params}`);
      if (seq !== msgLoadSeq) return;
      let items = data.items || [];
      if (prevKeep && state.filter === 'unread' && !items.some((x) => x.id === prevKeep.id)) {
        items = [{ ...prevKeep, isRead: true }, ...items];
      }
      state.messages = items;
      state.total = data.total || 0;
      renderMessageList();
    } catch (err) {
      if (seq !== msgLoadSeq) return;
      toast(err.message, 'error');
    }
  }

  function renderMessageList() {
    renderLimitBar();
    const listEl = $('#msg-list');
    listEl.innerHTML = '';
    listEl.classList.toggle('selecting', state.checkedIds.size > 0);
    $('#bulk-bar').classList.toggle('hidden', state.checkedIds.size === 0);
    $('#bulk-count').textContent = t('selectedCount', { n: state.checkedIds.size });

    const unreadInList = state.messages.filter((m) => !m.isRead).length;
    const scopeUnread = scopeUnreadCount(state.view.scope, state.view.id);
    const badgeCount = (state.query || state.filter === 'starred') ? unreadInList : scopeUnread;
    const badge = $('#list-unread-badge');
    badge.textContent = badgeCount;
    badge.classList.toggle('hidden', badgeCount === 0);
    const markAllBtn = $('#btn-mark-all-read');
    if (markAllBtn) markAllBtn.disabled = scopeUnread === 0;

    if (state.messages.length === 0) {
      const empty = document.createElement('div');
      empty.className = 'reader-empty';
      empty.style.padding = '2.5rem 1rem';
      if (state.query) {
        empty.innerHTML = `<div class="empty-sub">${esc(t('noSearchEmpty'))}</div><button type="button" class="btn btn-sm empty-action-btn" data-act="clear-q">${esc(t('clearSearch'))}</button>`;
        empty.querySelector('[data-act="clear-q"]').onclick = () => {
          $('#search-input').value = '';
          state.query = '';
          $('#btn-search-clear').classList.add('hidden');
          loadMessages();
        };
      } else if (state.filter === 'unread') {
        empty.innerHTML = `<div class="empty-sub">${esc(t('noUnreadEmpty'))}</div><button type="button" class="btn btn-sm empty-action-btn" data-act="show-all">${esc(t('viewAllMessages'))}</button>`;
        empty.querySelector('[data-act="show-all"]').onclick = () => { setFilter('all'); loadMessages(); };
      } else if (state.filter === 'starred') {
        empty.innerHTML = `<div class="empty-sub">${esc(t('noStarredEmpty'))}</div><button type="button" class="btn btn-sm empty-action-btn" data-act="show-all">${esc(t('viewAllMessages'))}</button>`;
        empty.querySelector('[data-act="show-all"]').onclick = () => { setFilter('all'); loadMessages(); };
      } else {
        empty.innerHTML = `<div class="empty-sub">${esc(t('noMessages'))}</div>`;
      }
      listEl.appendChild(empty);
      return;
    }

    for (const m of state.messages) {
      const row = document.createElement('div');
      const checked = state.checkedIds.has(m.id);
      row.className = `msg-row ${m.isRead ? '' : 'unread'} ${state.selectedMsgId === m.id ? 'selected' : ''} ${checked ? 'checked' : ''}`;
      const sender = m.fromName || m.fromEmail || '(未知)';
      const msgAcc = state.view.scope === 'all' ? state.accounts.find((a) => a.id === m.accountId) : null;
      const msgCat = msgAcc && msgAcc.categoryId ? state.categories.find((c) => c.id === msgAcc.categoryId) : null;
      row.innerHTML = `
        <input type="checkbox" class="msg-check" ${checked ? 'checked' : ''} />
        <div class="msg-avatar" style="background:${avatarColor(m.fromEmail || sender)}">${esc(initials(m.fromName, m.fromEmail))}</div>
        <div class="msg-body">
          <div class="msg-row-top">
            <div class="msg-sender-wrap">
              ${msgCat ? `<span class="dot msg-cat-dot" style="background:${esc(msgCat.color || '#3B6CF5')}" title="${esc(msgCat.name)}"></span>` : ''}
              <span class="msg-sender">${esc(sender)}</span>
            </div>
            <span class="msg-date">${esc(formatDate(m.dateTs))}</span>
          </div>
          <div class="msg-subject">${esc(m.subject || '(无主题)')}</div>
          <div class="msg-snippet-row">
            <span class="msg-snippet">${esc(m.snippet || '')}</span>
            <span style="display:inline-flex;align-items:center;gap:0.2rem;flex-shrink:0">
              ${m.hasAttachments ? `<svg class="ic" width="12" height="12" style="color:var(--muted)"><use href="#ic-clip"/></svg>` : ''}
              <button type="button" class="star-btn ${m.isStarred ? 'starred' : ''}" data-act="star">
                <svg class="ic" width="13" height="13"><use href="#ic-star"/></svg>
              </button>
            </span>
          </div>
        </div>
      `;
      row.querySelector('.msg-check').onclick = (e) => {
        e.stopPropagation();
        if (e.target.checked) state.checkedIds.add(m.id); else state.checkedIds.delete(m.id);
        renderMessageList();
      };
      row.querySelector('[data-act="star"]').onclick = async (e) => {
        e.stopPropagation();
        await triage(m.isStarred ? 'unstar' : 'star', [m.id]);
      };
      row.onclick = () => openMessage(m.id);
      listEl.appendChild(row);
    }

    if (!state.showAllInView && !state.query && state.total > state.messages.length) {
      const moreBtn = document.createElement('button');
      moreBtn.type = 'button';
      moreBtn.className = 'list-more-bar';
      moreBtn.textContent = t('moreOlderHint', { n: state.total - state.messages.length });
      moreBtn.onclick = refreshAllCurrentView;
      listEl.appendChild(moreBtn);
    }
  }

  function syncReaderActionButtons(d) {
    if (!d) return;
    $('#act-toggle-star').classList.toggle('active', !!d.isStarred);
    const readBtn = $('#act-toggle-read');
    if (readBtn) {
      const useEl = readBtn.querySelector('use');
      if (useEl) useEl.setAttribute('href', d.isRead ? '#ic-mail-unread' : '#ic-mail-open');
      readBtn.title = t(d.isRead ? 'markUnreadBtn' : 'markReadBtn');
    }
  }

  let markReadTimer = null;
  async function openMessage(id) {
    state.selectedMsgId = id;
    renderMessageList();
    $('#reader-topbar').classList.remove('hidden');
    $('#reader-content').innerHTML = `<div class="reader-empty"><div class="empty-sub">${esc(t('loading'))}</div></div>`;
    try {
      const detail = await api(`/api/messages/${id}`);
      state.activeDetail = detail;
      renderReader(detail);
      if (markReadTimer) clearTimeout(markReadTimer);
      if (!detail.isRead && state.settings.markReadDelayMs >= 0) {
        markReadTimer = setTimeout(() => {
          if (state.selectedMsgId === id) triage('read', [id], { fromAutoRead: true });
        }, state.settings.markReadDelayMs);
      }
    } catch (err) {
      $('#reader-content').innerHTML = `<div class="reader-empty"><div class="alert-box alert-danger">${esc(err.message)}</div></div>`;
    }
  }

  function renderReaderEmpty() {
    $('#reader-topbar').classList.add('hidden');
    $('#reader-content').innerHTML = `
      <div class="reader-empty">
        <div class="empty-card">
          <div class="empty-icon"><svg class="ic" width="22" height="22"><use href="#ic-plane"/></svg></div>
          <div class="empty-title">${esc(t('emptyTitle'))}</div>
          <div class="empty-sub">${esc(t('emptySub'))}</div>
          <div class="kbd-grid">
            <div class="kbd-item"><kbd>J</kbd><kbd>K</kbd><span>${esc(t('kbdSwitch'))}</span></div>
            <div class="kbd-item"><kbd>C</kbd><span>${esc(t('kbdCompose'))}</span></div>
            <div class="kbd-item"><kbd>R</kbd><span>${esc(t('kbdReply'))}</span></div>
            <div class="kbd-item"><kbd>E</kbd><span>${esc(t('kbdArchive'))}</span></div>
            <div class="kbd-item"><kbd>#</kbd><span>${esc(t('kbdDelete'))}</span></div>
            <div class="kbd-item"><kbd>/</kbd><span>${esc(t('kbdSearch'))}</span></div>
          </div>
        </div>
      </div>
    `;
  }

  function renderReader(d) {
    syncReaderActionButtons(d);
    const hasRemote = d.bodyHtml && /<img[^>]+src=["']https?:\/\//i.test(d.bodyHtml);
    const imagesBlocked = hasRemote && state.settings.blockRemoteImages && !state.allowImagesFor.has(d.id);
    const isDarkActive = isDarkResolved(state.settings.theme);
    const darkenBody = isDarkActive && (state.darkBodyOverride.has(d.id) ? state.darkBodyOverride.get(d.id) : state.settings.darkMailContent);

    const wrap = document.createElement('div');
    wrap.style.display = 'flex';
    wrap.style.flexDirection = 'column';
    wrap.style.flex = '1';

    const head = document.createElement('div');
    head.className = 'reader-head';
    head.innerHTML = `
      <h1 class="reader-subject">${esc(d.subject || '(无主题)')}</h1>
      <div class="reader-meta-row">
        <div class="reader-sender-block">
          <div class="reader-avatar" style="background:${avatarColor(d.fromEmail || d.fromName)}">${esc(initials(d.fromName, d.fromEmail))}</div>
          <div style="min-width:0">
            <div>
              <span class="reader-from-name">${esc(d.fromName || d.fromEmail)}</span>
              <span class="reader-from-addr" id="reader-copy-from" title="点击复制邮箱">${esc(d.fromEmail ? `<${d.fromEmail}>` : '')}</span>
            </div>
            <div class="reader-to-line">To: ${esc((d.toList || []).join(', ') || d.accountEmail)}${(d.ccList || []).length ? ` · Cc: ${esc(d.ccList.join(', '))}` : ''}</div>
          </div>
        </div>
        <div class="reader-date">${esc(new Date(d.dateTs * 1000).toLocaleString())}</div>
      </div>
      ${(d.attachments || []).length ? `<div class="att-strip">${d.attachments.map((a) => `
        <a class="att-chip" href="/api/messages/${encodeURIComponent(d.id)}/attachments/${a.index}" download="${esc(a.filename)}">
          <svg class="ic" width="13" height="13"><use href="#ic-clip"/></svg>
          <span>${esc(a.filename)}</span>
          <span style="color:var(--muted)">(${Math.max(1, Math.round(a.size / 1024))} KB)</span>
        </a>`).join('')}</div>` : ''}
    `;
    head.querySelector('#reader-copy-from').onclick = () => { if (d.fromEmail) copyText(d.fromEmail, t('emailCopied', { email: d.fromEmail })); };
    wrap.appendChild(head);

    if (imagesBlocked) {
      const banner = document.createElement('div');
      banner.className = 'remote-banner';
      banner.innerHTML = `<span>${esc(t('remoteBlocked'))}</span><button type="button" class="btn btn-sm" id="btn-allow-img">${esc(t('loadImages'))}</button>`;
      banner.querySelector('#btn-allow-img').onclick = () => { state.allowImagesFor.add(d.id); renderReader(d); };
      wrap.appendChild(banner);
    }

    if (d.bodyHtml && d.bodyHtml.trim()) {
      const frameWrap = document.createElement('div');
      frameWrap.className = 'reader-frame-wrap';
      const iframe = document.createElement('iframe');
      iframe.className = 'reader-iframe';
      iframe.sandbox = 'allow-scripts allow-popups';
      const safeHtml = imagesBlocked
        ? d.bodyHtml.replace(/(<img[^>]+)src=["']https?:\/\/[^"']+["']/gi, '$1src="" alt="[blocked]"')
        : d.bodyHtml;
      const fontSize = state.settings.uiScale === 'small' ? 13 : state.settings.uiScale === 'large' ? 15.5 : 14;
      const darkFilter = darkenBody
        ? 'html{filter:invert(0.92) hue-rotate(180deg);background:#fff;color-scheme:dark}img,video{filter:invert(1) hue-rotate(180deg)}'
        : '';
      iframe.srcdoc = `<!doctype html><html><head><meta charset="utf-8"><meta http-equiv="Content-Security-Policy" content="default-src 'none'; img-src ${imagesBlocked ? 'data:' : 'https: http: data:'}; style-src 'unsafe-inline'; script-src 'unsafe-inline';"><style>*{box-sizing:border-box}html,body{margin:0;padding:0;font-family:system-ui,-apple-system,"Segoe UI",sans-serif;font-size:${fontSize}px;line-height:1.55;color:#111;background:#fff;word-break:break-word}body{padding:16px}img{max-width:100%;height:auto}a{color:#2553d6}${darkFilter}</style></head><body>${safeHtml}<script>
        function sendH(){parent.postMessage({type:'jmr-h',h:document.body.scrollHeight+24},'*');}
        window.addEventListener('load',sendH); new ResizeObserver(sendH).observe(document.body);
        document.addEventListener('click',function(e){var a=e.target.closest('a');if(a&&a.href){e.preventDefault();parent.postMessage({type:'jmr-link',url:a.href},'*');}});
        setTimeout(sendH,80);
      </script></body></html>`;
      frameWrap.appendChild(iframe);
      wrap.appendChild(frameWrap);
      if (darkenBody) iframe.style.background = '#15161a';
    } else {
      const plain = document.createElement('div');
      plain.className = 'reader-plain';
      plain.textContent = d.bodyText || d.snippet || '';
      wrap.appendChild(plain);
    }

    const content = $('#reader-content');
    content.innerHTML = '';
    content.appendChild(wrap);
  }

  window.addEventListener('message', (e) => {
    if (!e.data) return;
    if (e.data.type === 'jmr-h') {
      const iframe = $('.reader-iframe');
      if (iframe && e.data.h > 80) iframe.style.height = `${e.data.h}px`;
    } else if (e.data.type === 'jmr-link' && e.data.url) {
      api('/api/open-url', { method: 'POST', body: JSON.stringify({ url: e.data.url }) }).catch((err) => toast(err.message, 'error'));
    }
  });

  async function triage(action, ids, opts = {}) {
    if (!ids.length) return;
    await api('/api/messages/triage', { method: 'POST', body: JSON.stringify({ action, messageIds: ids }) });
    for (const id of ids) {
      const m = state.messages.find((x) => x.id === id);
      if (m) {
        if (action === 'read') m.isRead = true;
        if (action === 'unread') m.isRead = false;
        if (action === 'star') m.isStarred = true;
        if (action === 'unstar') m.isStarred = false;
      }
      if (state.activeDetail && state.activeDetail.id === id) {
        if (action === 'read') state.activeDetail.isRead = true;
        if (action === 'unread') state.activeDetail.isRead = false;
        if (action === 'star') state.activeDetail.isStarred = true;
        if (action === 'unstar') state.activeDetail.isStarred = false;
      }
    }
    if (action === 'archive' || action === 'trash' || action === 'delete') {
      state.messages = state.messages.filter((m) => !ids.includes(m.id));
      state.checkedIds.clear();
      if (ids.includes(state.selectedMsgId)) { state.selectedMsgId = null; state.activeDetail = null; renderReaderEmpty(); }
    }
    if (opts.fromAutoRead && action === 'read' && state.filter === 'unread') {
      state.keepInUnreadId = ids[0];
    }
    if (state.activeDetail) syncReaderActionButtons(state.activeDetail);
    if (!opts.fromAutoRead && action === 'read' && state.filter === 'unread') {
      if (state.messages.every((m) => m.isRead)) {
        setFilter('all');
        await loadMessages();
        setTimeout(() => refreshBootstrap(true), 250);
        return;
      }
    }
    renderMessageList();
    setTimeout(() => refreshBootstrap(true), 250);
  }

  async function syncAccount(id) {
    state.syncing.add(id);
    updateSyncFooter();
    renderSidebar();
    await api(`/api/accounts/${id}/sync`, { method: 'POST' }).catch((e) => toast(e.message, 'error'));
  }

  async function syncAll() {
    if (state.accounts.length === 0) { openAddAccountModal(); return; }
    state.accounts.forEach((a) => state.syncing.add(a.id));
    updateSyncFooter();
    renderSidebar();
    await api('/api/sync/all', { method: 'POST' }).catch((e) => toast(e.message, 'error'));
  }

  // ==================== Modals Helper ====================
  function openModal(title, sub, wide = false) {
    modalOnCancel = null;
    $('#modal-title').textContent = title;
    $('#modal-sub').textContent = sub || '';
    $('#modal-sub').classList.toggle('hidden', !sub);
    $('#modal-card').classList.toggle('wide', wide);
    $('#modal-body').innerHTML = '';
    $('#modal-foot').innerHTML = '';
    $('#modal-foot').classList.add('hidden');
    $('#modal-backdrop').classList.remove('hidden');
  }

  function closeModal() {
    if (state.activeModal === 'addAccount' && state.oauthFlow.state === 'pending') {
      api('/api/accounts/oauth/cancel', { method: 'POST' }).catch(() => {});
      state.oauthFlow = { state: 'idle', provider: '', authUrl: '', error: '' };
    }
    const onCancel = modalOnCancel;
    modalOnCancel = null;
    if (typeof onCancel === 'function') onCancel();
    state.activeModal = null;
    $('#modal-backdrop').classList.add('hidden');
  }

  function openConfirmModal({ title, sub = '', message, confirmLabel, danger = false, onConfirm }) {
    state.activeModal = 'confirm';
    openModal(title, sub);
    $('#modal-body').innerHTML = `<div style="font-size:0.86rem;line-height:1.55;color:var(--ink-2)">${esc(message)}</div>`;
    const foot = $('#modal-foot');
    foot.classList.remove('hidden');
    foot.innerHTML = `<button type="button" class="btn" id="cf-cancel">${esc(t('cancel'))}</button><button type="button" class="btn ${danger ? 'btn-danger' : 'btn-primary'}" id="cf-ok">${esc(confirmLabel)}</button>`;
    $('#cf-cancel').onclick = closeModal;
    $('#cf-ok').onclick = async () => {
      const btn = $('#cf-ok');
      btn.disabled = true;
      closeModal();
      await onConfirm();
    };
  }

  // -------------------- Create / Edit Category Modal --------------------
  function openNewCategoryModal() { openCategoryModal(null); }

  function openCategoryModal(existingCat = null) {
    const isEdit = !!existingCat;
    state.activeModal = isEdit ? 'editCat' : 'newCat';
    openModal(t(isEdit ? 'editCat' : 'newCategory'), '');
    let pickedColor = existingCat ? (existingCat.color || '#3B6CF5') : COLORS[state.categories.length % COLORS.length];
    const initName = existingCat ? existingCat.name : '';
    $('#modal-body').innerHTML = `
      <div class="preview-box">
        <div style="display:flex;align-items:center;gap:0.5rem;min-width:0">
          <span class="dot" id="cat-pv-dot" style="background:${esc(pickedColor)}"></span>
          <span class="cat-title" id="cat-pv-name">${esc(initName || '分类名称')}</span>
        </div>
        <span class="badge">侧边栏预览</span>
      </div>
      <div class="field">
        <label class="field-label">分类名称</label>
        <input class="input" id="cat-name-input" value="${esc(initName)}" placeholder="例如：Work / Personal / 备用" />
      </div>
      <div class="field">
        <label class="field-label">分类颜色</label>
        <div class="color-row">${COLORS.map((c) => `<button type="button" class="color-swatch ${c.toLowerCase() === pickedColor.toLowerCase() ? 'active' : ''}" data-c="${c}" style="background:${c}"></button>`).join('')}</div>
      </div>
    `;
    const syncCatPreview = () => {
      const v = $('#cat-name-input').value.trim();
      $('#cat-pv-name').textContent = v || '分类名称';
      $('#cat-pv-dot').style.background = pickedColor;
    };
    $('#cat-name-input').oninput = syncCatPreview;
    $('#modal-body').querySelectorAll('.color-swatch').forEach((btn) => {
      btn.onclick = () => {
        pickedColor = btn.dataset.c;
        $('#modal-body').querySelectorAll('.color-swatch').forEach((x) => x.classList.toggle('active', x === btn));
        syncCatPreview();
      };
    });
    const foot = $('#modal-foot'); foot.classList.remove('hidden');
    foot.innerHTML = `<button type="button" class="btn" id="m-cancel">${t('cancel')}</button><button type="button" class="btn btn-primary" id="m-ok">${t('save')}</button>`;
    $('#m-cancel').onclick = closeModal;
    const submit = async () => {
      const name = $('#cat-name-input').value.trim();
      if (!name) return;
      try {
        if (isEdit) {
          await api(`/api/categories/${existingCat.id}`, { method: 'PATCH', body: JSON.stringify({ name, color: pickedColor }) });
          if (state.view.scope === 'category' && state.view.id === existingCat.id) {
            state.view.title = name;
            $('#list-title').textContent = name;
          }
          toast(t('catUpdated', { name }), 'success');
        } else {
          await api('/api/categories', { method: 'POST', body: JSON.stringify({ name, color: pickedColor }) });
          toast(t('catCreated', { name }), 'success');
        }
        closeModal();
        await refreshBootstrap();
      } catch (e) { toast(e.message, 'error'); }
    };
    $('#m-ok').onclick = submit;
    $('#cat-name-input').onkeydown = (e) => { if (e.key === 'Enter') submit(); };
    setTimeout(() => $('#cat-name-input').focus(), 20);
  }

  // -------------------- Add Account Modal (OAuth + MX Auto-Detect) --------------------
  let addModalState = { catId: '', showOther: false, showServers: false, suggestion: null, editedDomain: '', reqSeq: 0, timer: null };

  function openAddAccountModal(initialCatId = '') {
    state.activeModal = 'addAccount';
    addModalState = { catId: initialCatId || '', showOther: false, showServers: false, suggestion: null, editedDomain: '', reqSeq: 0, timer: null };
    state.oauthFlow = { state: 'idle', provider: '', authUrl: '', error: '' };
    renderAddAccountModal();
  }

  function noteTextFor(code) {
    const map = {
      no_mx_google_workspace: t('noteNoMxGoogle'),
      no_mx_microsoft_365: t('noteNoMxMicrosoft'),
      google_workspace: t('noteGoogleWorkspace'),
      microsoft_365: t('noteMicrosoft365'),
      app_password_qq: t('noteAppPasswordQQ'),
      app_password_163: t('noteAppPassword163'),
      app_password_icloud: t('noteAppPasswordIcloud'),
      app_password_yahoo: t('noteAppPasswordYahoo'),
      no_mx_domain: t('noteNoMxDomain'),
      custom_guessed: t('noteCustomGuessed'),
    };
    return map[code] || '';
  }

  function renderAddAccountModal() {
    if (state.activeModal !== 'addAccount') return;
    openModal(t('addTitle'), t('addSub'));
    const body = $('#modal-body');

    // Category pill selector
    const catField = document.createElement('div');
    catField.className = 'field';
    catField.innerHTML = `<div class="field-label">${esc(t('targetCat'))}</div><div class="pill-bar" id="add-cat-pills">
      <button type="button" class="cat-pill ${addModalState.catId === '' ? 'active' : ''}" data-id="">${esc(t('uncategorized'))}</button>
      ${state.categories.map((c) => `<button type="button" class="cat-pill ${addModalState.catId === c.id ? 'active' : ''}" data-id="${c.id}"><span class="dot-round" style="background:${esc(c.color)}"></span>${esc(c.name)}</button>`).join('')}
    </div>`;
    catField.querySelectorAll('.cat-pill').forEach((p) => {
      p.onclick = () => { addModalState.catId = p.dataset.id; renderAddAccountModal(); };
    });
    body.appendChild(catField);

    if (state.oauthFlow.state === 'pending') {
      const box = document.createElement('div');
      box.className = 'other-panel';
      box.style.alignItems = 'center';
      box.style.textAlign = 'center';
      box.innerHTML = `
        <div style="display:flex;align-items:center;justify-content:center;gap:0.65rem">
          ${state.oauthFlow.provider ? providerIconSvg(state.oauthFlow.provider, 20) : ''}
          <svg class="ic spin" width="22" height="22" style="color:var(--accent)"><use href="#ic-sync"/></svg>
        </div>
        <div style="font-weight:600">${esc(t('waitingAuth'))}</div>
        ${state.oauthFlow.authUrl ? `<button type="button" class="btn btn-sm" id="btn-copy-oauth">${esc(t('copyAuthLink'))}</button>` : ''}
        <button type="button" class="btn btn-sm" id="btn-cancel-oauth">${esc(t('cancel'))}</button>
      `;
      if (state.oauthFlow.authUrl) box.querySelector('#btn-copy-oauth').onclick = () => copyText(state.oauthFlow.authUrl, t('linkCopied'));
      box.querySelector('#btn-cancel-oauth').onclick = () => {
        api('/api/accounts/oauth/cancel', { method: 'POST' }).catch(() => {});
        state.oauthFlow = { state: 'idle', provider: '', authUrl: '', error: '' };
        renderAddAccountModal();
      };
      body.appendChild(box);
      return;
    }

    if (state.oauthFlow.state === 'error') {
      const orgBlocked = /admin_policy_enforced|access_denied|org_internal|unauthorized_client/i.test(state.oauthFlow.error || '');
      const errBox = document.createElement('div');
      errBox.className = 'alert-box alert-danger';
      errBox.innerHTML = `<div><strong>授权失败：</strong>${esc(state.oauthFlow.error)}</div>${orgBlocked ? `<div style="margin-top:0.35rem;color:var(--tone-amber-fg)">${esc(t('oauthOrgBlocked'))}</div>` : ''}`;
      body.appendChild(errBox);
      if (orgBlocked) addModalState.showOther = true;
    }

    const startOAuth = async (provider) => {
      state.oauthFlow = { state: 'pending', provider, authUrl: '', error: '' };
      renderAddAccountModal();
      try {
        const res = await api('/api/accounts/oauth/start', {
          method: 'POST',
          body: JSON.stringify({ provider, categoryId: addModalState.catId }),
        });
        state.oauthFlow.authUrl = res.authUrl || '';
        renderAddAccountModal();
      } catch (e) {
        state.oauthFlow = { state: 'error', provider, authUrl: '', error: e.message };
        renderAddAccountModal();
      }
    };

    const gBtn = document.createElement('button');
    gBtn.type = 'button'; gBtn.className = 'oauth-card-btn'; gBtn.disabled = !state.oauthConfigured.google;
    gBtn.innerHTML = `<div class="oauth-ico-box">${providerIconSvg('google', 20)}</div><div class="oauth-texts"><div class="oauth-title">${esc(t('googleSignIn'))}</div><div class="oauth-sub">${esc(t('googleSub'))}</div></div><svg class="ic" width="15" height="15"><use href="#ic-chev-right"/></svg>`;
    gBtn.onclick = () => startOAuth('google');
    body.appendChild(gBtn);

    const mBtn = document.createElement('button');
    mBtn.type = 'button'; mBtn.className = 'oauth-card-btn'; mBtn.disabled = !state.oauthConfigured.microsoft;
    mBtn.innerHTML = `<div class="oauth-ico-box">${providerIconSvg('microsoft', 18)}</div><div class="oauth-texts"><div class="oauth-title">${esc(t('msSignIn'))}</div><div class="oauth-sub">${esc(t('msSub'))}</div></div><svg class="ic" width="15" height="15"><use href="#ic-chev-right"/></svg>`;
    mBtn.onclick = () => startOAuth('microsoft');
    body.appendChild(mBtn);

    const oBtn = document.createElement('button');
    oBtn.type = 'button'; oBtn.className = 'oauth-card-btn';
    oBtn.innerHTML = `<div class="oauth-ico-box">${providerIconSvg('imap', 18)}</div><div class="oauth-texts"><div class="oauth-title">${esc(t('otherSignIn'))}</div><div class="oauth-sub">${esc(t('otherSub'))}</div></div><svg class="ic" width="15" height="15"><use href="#${addModalState.showOther ? 'ic-chev-down' : 'ic-chev-right'}"/></svg>`;
    oBtn.onclick = () => { addModalState.showOther = !addModalState.showOther; renderAddAccountModal(); };
    body.appendChild(oBtn);

    if (addModalState.showOther) {
      const panel = document.createElement('form');
      panel.className = 'other-panel';
      panel.innerHTML = `
        <div class="field">
          <div style="display:flex;align-items:center;justify-content:space-between">
            <label class="field-label">邮箱地址</label>
            <span id="detect-pill" class="badge hidden"></span>
          </div>
          <input class="input" type="email" id="m-email" placeholder="name@company.com" required />
        </div>
        <div id="detect-note" class="hidden"></div>
        <div class="field">
          <label class="field-label">密码 / 授权码</label>
          <input class="input" type="password" id="m-pass" placeholder="输入邮箱密码或应用专用密码" required />
        </div>
        <button type="button" class="btn btn-sm" id="btn-toggle-srv" style="justify-content:space-between">
          <span>${esc(t('serverSettings'))}</span>
          <span id="srv-summary" style="font-family:monospace;font-size:0.7rem;color:var(--muted)"></span>
        </button>
        <div id="srv-fields" class="${addModalState.showServers ? '' : 'hidden'}" style="display:flex;flex-direction:column;gap:0.42rem">
          <div class="server-grid">
            <span class="field-label">IMAP</span>
            <input class="input" id="m-ihost" placeholder="imap.example.com" />
            <input class="input" id="m-iport" type="number" value="993" />
            <select class="select" id="m-isec"><option value="tls">SSL/TLS</option><option value="starttls">STARTTLS</option><option value="none">None</option></select>
          </div>
          <div class="server-grid">
            <span class="field-label">SMTP</span>
            <input class="input" id="m-shost" placeholder="smtp.example.com" />
            <input class="input" id="m-sport" type="number" value="587" />
            <select class="select" id="m-ssec"><option value="starttls">STARTTLS</option><option value="tls">SSL/TLS</option><option value="none">None</option></select>
          </div>
          <div class="field">
            <input class="input" id="m-user" placeholder="用户名（选填，留空默认与邮箱相同）" />
          </div>
        </div>
        <div id="m-err" class="alert-box alert-danger hidden"></div>
        <button type="submit" class="btn btn-primary" id="m-submit">${esc(t('testAndSignIn'))}</button>
      `;

      const updateSummary = () => {
        const ih = $('#m-ihost', panel).value.trim();
        const sh = $('#m-shost', panel).value.trim();
        $('#srv-summary', panel).textContent = ih ? `${ih}:${$('#m-iport', panel).value} · ${sh}:${$('#m-sport', panel).value}` : '';
      };
      const srvFields = $('#srv-fields', panel);
      if (!addModalState.showServers) srvFields.style.display = 'none';
      $('#btn-toggle-srv', panel).onclick = () => {
        addModalState.showServers = !addModalState.showServers;
        srvFields.style.display = addModalState.showServers ? 'flex' : 'none';
      };

      const runDetect = async (val) => {
        const trimmed = val.trim();
        const dom = trimmed.split('@')[1] || '';
        if (!dom.includes('.')) return;
        const seq = ++addModalState.reqSeq;
        const pill = $('#detect-pill', panel);
        pill.classList.remove('hidden');
        pill.textContent = '识别中…';
        try {
          const s = await api('/api/accounts/detect', { method: 'POST', body: JSON.stringify({ email: trimmed }) });
          if (seq !== addModalState.reqSeq) return;
          if (!s || !s.domain) { pill.classList.add('hidden'); return; }
          const dp = /google/i.test(`${s.providerName || ''} ${s.noteCode || ''}`) ? 'google'
            : /microsoft|outlook|365/i.test(`${s.providerName || ''} ${s.noteCode || ''}`) ? 'microsoft' : '';
          pill.innerHTML = dp
            ? `<span style="display:inline-flex;align-items:center;gap:0.28rem">${providerIconSvg(dp, 12)}<span>已识别: ${esc(s.providerName)}</span></span>`
            : `已识别: ${esc(s.providerName)}`;
          if (addModalState.editedDomain !== s.domain) {
            $('#m-ihost', panel).value = s.imapHost || '';
            $('#m-iport', panel).value = s.imapPort || 993;
            $('#m-isec', panel).value = s.imapSecurity || 'tls';
            $('#m-shost', panel).value = s.smtpHost || '';
            $('#m-sport', panel).value = s.smtpPort || 587;
            $('#m-ssec', panel).value = s.smtpSecurity || 'starttls';
            updateSummary();
          }
          if (s.noteCode === 'custom_guessed' || s.noteCode === 'no_mx_domain') {
            addModalState.showServers = true;
            srvFields.style.display = 'flex';
          }
          const noteEl = $('#detect-note', panel);
          const msg = noteTextFor(s.noteCode);
          if (msg) {
            const warn = s.noteCode.startsWith('no_mx');
            noteEl.className = `alert-box ${warn ? 'alert-amber' : ''}`;
            noteEl.textContent = msg;
          } else {
            noteEl.className = 'hidden';
          }
        } catch { pill.classList.add('hidden'); }
      };

      const emailInput = $('#m-email', panel);
      emailInput.oninput = () => {
        if (addModalState.timer) clearTimeout(addModalState.timer);
        addModalState.timer = setTimeout(() => runDetect(emailInput.value), 420);
      };
      emailInput.onblur = () => runDetect(emailInput.value);
      ['#m-ihost', '#m-iport', '#m-isec', '#m-shost', '#m-sport', '#m-ssec'].forEach((id) => {
        $(id, panel).oninput = () => {
          const dom = (emailInput.value.split('@')[1] || '').trim().toLowerCase();
          if (dom) addModalState.editedDomain = dom;
          updateSummary();
        };
      });

      panel.onsubmit = async (e) => {
        e.preventDefault();
        const errEl = $('#m-err', panel);
        errEl.classList.add('hidden');
        const btn = $('#m-submit', panel);
        btn.disabled = true; btn.textContent = '正在测试连接…';
        try {
          const acc = await api('/api/accounts', {
            method: 'POST',
            body: JSON.stringify({
              email: emailInput.value.trim(),
              username: $('#m-user', panel).value.trim(),
              password: $('#m-pass', panel).value,
              imapHost: $('#m-ihost', panel).value.trim(),
              imapPort: Number($('#m-iport', panel).value) || 993,
              imapSecurity: $('#m-isec', panel).value,
              smtpHost: $('#m-shost', panel).value.trim(),
              smtpPort: Number($('#m-sport', panel).value) || 587,
              smtpSecurity: $('#m-ssec', panel).value,
              categoryId: addModalState.catId,
            }),
          });
          toast(`已登录 ${acc.email}`, 'success');
          await refreshBootstrap();
          closeModal();
        } catch (err) {
          errEl.textContent = err.message;
          errEl.classList.remove('hidden');
          addModalState.showServers = true;
          srvFields.style.display = 'flex';
        } finally {
          btn.disabled = false; btn.textContent = t('testAndSignIn');
        }
      };

      body.appendChild(panel);
    }

    const foot = $('#modal-foot'); foot.classList.remove('hidden');
    foot.innerHTML = `<button type="button" class="btn" id="m-close">${esc(t('close'))}</button>`;
    $('#m-close').onclick = closeModal;
  }

  // -------------------- Edit Account Modal --------------------
  function openEditAccountModal(acc) {
    state.activeModal = 'editAccount';
    openModal(t('editAccount'), acc.email);
    let pickedCat = acc.categoryId || '';
    const catObj = () => state.categories.find((c) => c.id === pickedCat) || null;
    const catName = () => (catObj() || {}).name || '';

    $('#modal-body').innerHTML = `
      <div class="preview-box">
        <div style="display:flex;align-items:center;gap:0.55rem;min-width:0">
          <span class="acc-provider-badge">${providerIconSvg(inferAccountProvider(acc), 16)}</span>
          <div class="acc-texts">
            <span class="acc-name" id="pv-name"></span>
            <span class="acc-email">${esc(acc.email)}</span>
          </div>
        </div>
        <span class="cat-tag-mini hidden" id="pv-cat-chip"></span>
      </div>
      <div class="field">
        <label class="field-label">账户备注（选填）</label>
        <input class="input" id="ea-name" value="${esc(acc.name === acc.email.split('@')[0] ? '' : acc.name)}" placeholder="${esc(acc.email.split('@')[0])}" />
      </div>
      <div class="field">
        <label class="field-label">发件人署名（选填）</label>
        <input class="input" id="ea-disp" value="${esc(acc.displayName === acc.email.split('@')[0] ? '' : acc.displayName)}" placeholder="${esc(acc.email.split('@')[0])}" />
      </div>
      <div class="field">
        <label class="field-label">所属分类</label>
        <select class="select" id="ea-cat">
          <option value="">${esc(t('uncategorized'))}</option>
          ${state.categories.map((c) => `<option value="${c.id}" ${c.id === pickedCat ? 'selected' : ''}>${esc(c.name)}</option>`).join('')}
        </select>
      </div>
      <div class="field">
        <label class="field-label">发件签名</label>
        <textarea class="textarea" id="ea-sig" placeholder="发送邮件时自动附在末尾…">${esc(acc.signatureText || '')}</textarea>
      </div>
    `;
    const syncPreview = () => {
      const localPart = acc.email.split('@')[0];
      const v = $('#ea-name').value.trim();
      const cn = catName();
      $('#pv-name').textContent = (!v || (cn && v.toLowerCase() === cn.toLowerCase())) ? localPart : v;
      const chip = $('#pv-cat-chip');
      const co = catObj();
      if (co) {
        chip.classList.remove('hidden');
        chip.innerHTML = `<span class="dot" style="width:7px;height:7px;border-radius:2px;background:${esc(co.color || '#3B6CF5')}"></span><span>${esc(co.name)}</span>`;
      } else {
        chip.classList.add('hidden');
        chip.innerHTML = '';
      }
    };
    syncPreview();
    $('#ea-name').oninput = syncPreview;
    $('#ea-cat').onchange = (e) => { pickedCat = e.target.value; syncPreview(); };

    const foot = $('#modal-foot'); foot.classList.remove('hidden');
    foot.innerHTML = `<button type="button" class="btn" id="m-cancel">${t('cancel')}</button><button type="button" class="btn btn-primary" id="m-save">${t('save')}</button>`;
    $('#m-cancel').onclick = closeModal;
    $('#m-save').onclick = async () => {
      const localPart = acc.email.split('@')[0];
      await api(`/api/accounts/${acc.id}`, {
        method: 'PATCH',
        body: JSON.stringify({
          name: $('#ea-name').value.trim() || localPart,
          displayName: $('#ea-disp').value.trim() || localPart,
          categoryId: pickedCat,
          signatureText: $('#ea-sig').value,
        }),
      });
      toast('账户已保存', 'success');
      closeModal();
      await refreshBootstrap();
    };
  }

  // -------------------- Compose / Reply / Forward Modal --------------------
  function openComposeModal(mode = 'new', ref = null) {
    if (state.accounts.length === 0) { openAddAccountModal(); return; }
    state.activeModal = 'compose';
    const title = mode === 'reply' ? t('reply') : mode === 'replyAll' ? t('replyAll') : mode === 'forward' ? t('forward') : t('compose');
    openModal(title, '', true);

    const defaultAcc = (ref && state.accounts.find((a) => a.id === ref.accountId))
      || (state.view.scope === 'account' && state.accounts.find((a) => a.id === state.view.id))
      || state.accounts[0];
    const toInit = mode === 'reply' || mode === 'replyAll' ? (ref?.replyTo || ref?.fromEmail || '') : '';
    const ccInit = mode === 'replyAll' ? (ref?.ccList || []).join(', ') : '';
    const subjInit = mode === 'new' ? '' : (mode === 'forward' ? `Fwd: ${ref?.subject || ''}` : (ref?.subject?.startsWith('Re:') ? ref.subject : `Re: ${ref?.subject || ''}`));
    const quote = ref && mode !== 'new' ? `<br><br><blockquote style="border-left:3px solid #ddd;padding-left:10px;color:#666;margin:0">${esc(ref.fromName || ref.fromEmail)} wrote:<br>${esc(ref.bodyText || ref.snippet || '').replace(/\n/g, '<br>')}</blockquote>` : '';
    const attachments = [];

    $('#modal-body').innerHTML = `
      <div class="field">
        <label class="field-label">发件人</label>
        <select class="select" id="c-from">${state.accounts.map((a) => `<option value="${a.id}" ${a.id === defaultAcc.id ? 'selected' : ''}>${esc(a.displayName ? `${a.displayName} <${a.email}>` : a.email)}</option>`).join('')}</select>
      </div>
      <div class="field">
        <label class="field-label">收件人（多个用逗号分隔）</label>
        <input class="input" id="c-to" value="${esc(toInit)}" placeholder="name@example.com" />
      </div>
      <div class="field">
        <label class="field-label">抄送 Cc（选填）</label>
        <input class="input" id="c-cc" value="${esc(ccInit)}" placeholder="cc@example.com" />
      </div>
      <div class="field">
        <label class="field-label">主题</label>
        <input class="input" id="c-subj" value="${esc(subjInit)}" placeholder="邮件主题" />
      </div>
      <div class="field">
        <div class="compose-toolbar">
          <button type="button" class="icon-btn" data-cmd="bold" title="粗体"><strong>B</strong></button>
          <button type="button" class="icon-btn" data-cmd="italic" title="斜体"><em>I</em></button>
          <button type="button" class="icon-btn" data-cmd="underline" title="下划线"><u>U</u></button>
          <button type="button" class="icon-btn" data-cmd="insertUnorderedList" title="列表">•</button>
          <button type="button" class="btn btn-sm" id="c-att-btn" style="margin-left:auto"><svg class="ic" width="13" height="13"><use href="#ic-clip"/></svg>添加附件</button>
          <input type="file" id="c-att-input" multiple class="hidden" />
        </div>
        <div class="compose-rich" id="c-body" contenteditable="true">${defaultAcc.signatureText ? `<br><br>--<br>${esc(defaultAcc.signatureText).replace(/\n/g, '<br>')}` : ''}${quote}</div>
        <div class="att-strip" id="c-att-list" style="margin-top:0.3rem"></div>
      </div>
    `;
    $('#modal-body').querySelectorAll('[data-cmd]').forEach((b) => {
      b.onclick = () => { document.execCommand(b.dataset.cmd, false); $('#c-body').focus(); };
    });
    const renderAtts = () => {
      $('#c-att-list').innerHTML = attachments.map((a, i) => `<span class="att-chip">${esc(a.filename)} <button type="button" data-i="${i}" style="border:0;background:transparent;padding:0;color:var(--muted)">×</button></span>`).join('');
      $('#c-att-list').querySelectorAll('button').forEach((b) => { b.onclick = () => { attachments.splice(Number(b.dataset.i), 1); renderAtts(); }; });
    };
    $('#c-att-btn').onclick = () => $('#c-att-input').click();
    $('#c-att-input').onchange = async (e) => {
      for (const file of Array.from(e.target.files || [])) {
        const b64 = await new Promise((resolve) => {
          const r = new FileReader();
          r.onload = () => resolve(String(r.result).split(',')[1] || '');
          r.readAsDataURL(file);
        });
        attachments.push({ filename: file.name, contentType: file.type || 'application/octet-stream', contentBase64: b64 });
      }
      renderAtts();
      e.target.value = '';
    };

    const foot = $('#modal-foot'); foot.classList.remove('hidden');
    foot.innerHTML = `<button type="button" class="btn" id="m-cancel">${t('cancel')}</button><button type="button" class="btn btn-primary" id="m-send"><svg class="ic" width="13" height="13"><use href="#ic-send"/></svg>发送</button>`;
    $('#m-cancel').onclick = closeModal;
    $('#m-send').onclick = async () => {
      const btn = $('#m-send');
      btn.disabled = true; btn.textContent = '发送中…';
      try {
        const to = $('#c-to').value.split(/[,;]/).map((s) => s.trim()).filter(Boolean);
        const cc = $('#c-cc').value.split(/[,;]/).map((s) => s.trim()).filter(Boolean);
        await api('/api/send', {
          method: 'POST',
          body: JSON.stringify({
            accountId: $('#c-from').value,
            to, cc, bcc: [],
            subject: $('#c-subj').value.trim(),
            bodyText: $('#c-body').innerText,
            bodyHtml: $('#c-body').innerHTML,
            inReplyTo: ref?.messageId || '',
            references: ref?.threadKey || '',
            attachments,
          }),
        });
        toast(t('sentToast'), 'success');
        closeModal();
      } catch (err) { toast(err.message, 'error'); btn.disabled = false; btn.textContent = '发送'; }
    };
  }

  // -------------------- Settings Modal (Live Preview) --------------------
  function openSettingsModal() {
    state.activeModal = 'settings';
    const orig = JSON.parse(JSON.stringify(state.settings));
    let tab = 'display';
    let saved = false;

    const renderTab = () => {
      openModal(t('settings'), '');
      const body = $('#modal-body');
      body.innerHTML = `
        <div class="settings-tabs">
          <button type="button" class="seg-btn ${tab === 'display' ? 'active' : ''}" data-tab="display">${esc(t('tabDisplay'))}</button>
          <button type="button" class="seg-btn ${tab === 'tray' ? 'active' : ''}" data-tab="tray">${esc(t('tabTray'))}</button>
          <button type="button" class="seg-btn ${tab === 'accounts' ? 'active' : ''}" data-tab="accounts">${esc(t('tabAccounts'))}</button>
          <button type="button" class="seg-btn ${tab === 'mcp' ? 'active' : ''}" data-tab="mcp">MCP</button>
        </div>
        <div id="st-content" style="display:flex;flex-direction:column;gap:0.75rem"></div>
      `;
      body.querySelectorAll('[data-tab]').forEach((b) => { b.onclick = () => { tab = b.dataset.tab; renderTab(); }; });
      const c = $('#st-content');

      if (tab === 'display') {
        c.innerHTML = `
          <div class="field">
            <div class="field-label">${esc(t('uiScale'))}</div>
            <div class="seg-group" id="st-scale">
              ${['small', 'medium', 'large'].map((v) => `<button type="button" class="seg-btn ${state.settings.uiScale === v ? 'active' : ''}" data-v="${v}">${esc(t(v))}</button>`).join('')}
            </div>
            <div class="field-help">${esc(t('uiScaleHelp'))}</div>
          </div>
          <div class="field">
            <div class="field-label">${esc(t('density'))}</div>
            <div class="seg-group" id="st-density">
              ${['compact', 'comfortable', 'spacious'].map((v) => `<button type="button" class="seg-btn ${state.settings.listDensity === v ? 'active' : ''}" data-v="${v}">${esc(t(v))}</button>`).join('')}
            </div>
          </div>
          <div class="field">
            <div class="field-label">${esc(t('theme'))}</div>
            <div class="seg-group" id="st-theme">
              ${['system', 'light', 'dark'].map((v) => `<button type="button" class="seg-btn ${state.settings.theme === v ? 'active' : ''}" data-v="${v}">${esc(t(v))}</button>`).join('')}
            </div>
          </div>
          <div class="field">
            <div class="field-label">${esc(t('language'))}</div>
            <div class="seg-group" style="grid-template-columns:1fr 1fr" id="st-lang">
              <button type="button" class="seg-btn ${state.settings.language === 'zh-CN' ? 'active' : ''}" data-v="zh-CN">中文</button>
              <button type="button" class="seg-btn ${state.settings.language === 'en' ? 'active' : ''}" data-v="en">English</button>
            </div>
          </div>
          <div class="setting-row"><span class="field-label">${esc(t('showAvatars'))}</span><button type="button" class="switch ${state.settings.showAvatars ? 'on' : ''}" id="sw-avatars"><span class="switch-knob"></span></button></div>
          <div class="setting-row"><span class="field-label">${esc(t('darkMailContent'))}</span><button type="button" class="switch ${state.settings.darkMailContent ? 'on' : ''}" id="sw-darkbody"><span class="switch-knob"></span></button></div>
          <div class="setting-row"><span class="field-label">${esc(t('blockImages'))}</span><button type="button" class="switch ${state.settings.blockRemoteImages ? 'on' : ''}" id="sw-blockimg"><span class="switch-knob"></span></button></div>
        `;
        $('#st-scale').querySelectorAll('button').forEach((b) => { b.onclick = () => { state.settings.uiScale = b.dataset.v; applyVisualSettings(); renderTab(); }; });
        $('#st-density').querySelectorAll('button').forEach((b) => { b.onclick = () => { state.settings.listDensity = b.dataset.v; applyVisualSettings(); renderTab(); }; });
        $('#st-theme').querySelectorAll('button').forEach((b) => { b.onclick = () => { state.settings.theme = b.dataset.v; applyVisualSettings(); if (state.activeDetail) renderReader(state.activeDetail); renderTab(); }; });
        $('#st-lang').querySelectorAll('button').forEach((b) => { b.onclick = () => { state.settings.language = b.dataset.v; applyVisualSettings(); renderSidebar(); renderTab(); }; });
        $('#sw-avatars').onclick = () => { state.settings.showAvatars = !state.settings.showAvatars; applyVisualSettings(); renderTab(); };
        $('#sw-darkbody').onclick = () => { state.settings.darkMailContent = !state.settings.darkMailContent; if (state.activeDetail) renderReader(state.activeDetail); renderTab(); };
        $('#sw-blockimg').onclick = () => { state.settings.blockRemoteImages = !state.settings.blockRemoteImages; if (state.activeDetail) renderReader(state.activeDetail); renderTab(); };
      } else if (tab === 'tray') {
        const curLimit = Number(state.settings.syncLimit) || 10;
        c.innerHTML = `
          <div class="field">
            <div class="field-label">${esc(t('syncLimitLabel'))}</div>
            <div class="seg-group" style="grid-template-columns:repeat(5,1fr)" id="st-sync-limit">
              ${[5, 10, 20, 50, 100].map((v) => `<button type="button" class="seg-btn ${curLimit === v ? 'active' : ''}" data-v="${v}">${v}</button>`).join('')}
            </div>
            <div class="field-help">${esc(t('syncLimitHelp'))}</div>
          </div>
          <div class="setting-row">
            <div><div class="field-label">${esc(t('closeToTray'))}</div><div class="field-help">托盘后台持续收信，关窗自动释放 WebView2 内存（省下约 200MB）</div></div>
            <button type="button" class="switch ${state.settings.closeToTray ? 'on' : ''}" id="sw-tray"><span class="switch-knob"></span></button>
          </div>
          <div class="field">
            <div class="field-label">独立数据目录</div>
            <div class="alert-box" style="font-family:monospace;word-break:break-all">${esc(state.dataDir)}</div>
          </div>
        `;
        $('#st-sync-limit').querySelectorAll('button').forEach((b) => {
          b.onclick = () => {
            state.settings.syncLimit = Number(b.dataset.v);
            state.showAllInView = false;
            loadMessages();
            renderTab();
          };
        });
        $('#sw-tray').onclick = () => { state.settings.closeToTray = !state.settings.closeToTray; renderTab(); };
      } else if (tab === 'mcp') {
        c.innerHTML = `<div class="alert-box">正在读取 MCP 状态…</div>`;
        api('/api/mcp/status').then((st) => {
          if (tab !== 'mcp' || state.activeModal !== 'settings') return;
          const snippetsHtml = (st.snippets || []).map((sn, i) => `
            <div class="field">
              <div style="display:flex;align-items:center;justify-content:space-between">
                <span class="field-label">${esc(sn.label)}</span>
                <button type="button" class="btn btn-sm" data-copy-sn="${i}">复制</button>
              </div>
              <pre class="alert-box" style="margin:0;font-family:monospace;font-size:0.72rem;overflow-x:auto;white-space:pre-wrap;word-break:break-all">${esc(sn.code)}</pre>
            </div>`).join('');
          c.innerHTML = `
            <div class="setting-row">
              <div>
                <div class="field-label">JoelMailMCP.exe</div>
                <div class="field-help" style="font-family:monospace;word-break:break-all">${esc(st.executablePath || '')}</div>
              </div>
              <span class="badge ${st.executableExists ? 'badge-accent' : ''}">${st.executableExists ? '已就绪' : '未找到'}</span>
            </div>
            <div class="setting-row">
              <div>
                <div class="field-label">Magpie 注册状态</div>
                <div class="field-help">${st.magpieRegistered ? `已接入 joel-mail（闲置 ${st.idleTimeoutSec}s 释放，分发：${(st.magpieAgents || []).join(', ')}）` : '尚未在 Magpie Library 中检测到 joel-mail'}</div>
              </div>
              <button type="button" class="btn btn-sm btn-primary" id="btn-mcp-test">运行自检测试</button>
            </div>
            <div id="mcp-test-res" class="hidden"></div>
            ${snippetsHtml}
          `;
          c.querySelectorAll('[data-copy-sn]').forEach((b) => {
            b.onclick = () => copyText(st.snippets[Number(b.dataset.copySn)].code, '已复制 MCP 配置');
          });
          $('#btn-mcp-test').onclick = async () => {
            const btn = $('#btn-mcp-test');
            const out = $('#mcp-test-res');
            btn.disabled = true; btn.textContent = '测试中…';
            out.className = 'hidden';
            try {
              const r = await api('/api/mcp/test', { method: 'POST' });
              if (r.success) {
                out.className = 'alert-box';
                out.textContent = `握手成功：${r.serverName} · ${r.toolCount} 个工具 · ${r.accountCount} 个账号 · ${r.elapsedMs}ms`;
              } else {
                out.className = 'alert-box alert-danger';
                out.textContent = `自检失败：${r.error || '未知错误'}`;
              }
            } catch (e) {
              out.className = 'alert-box alert-danger';
              out.textContent = `自检失败：${e.message}`;
            } finally {
              btn.disabled = false; btn.textContent = '运行自检测试';
            }
          };
        }).catch((e) => {
          c.innerHTML = `<div class="alert-box alert-danger">${esc(e.message)}</div>`;
        });
      } else {
        c.innerHTML = state.accounts.length === 0
          ? `<div class="alert-box">尚未添加邮箱账号</div>`
          : state.accounts.map((a) => {
              const ac = a.categoryId ? state.categories.find((x) => x.id === a.categoryId) : null;
              const catChip = ac
                ? `<span class="cat-tag-mini"><span class="dot" style="width:7px;height:7px;border-radius:2px;background:${esc(ac.color || '#3B6CF5')}"></span><span>${esc(ac.name)}</span></span>`
                : '';
              return `
              <div class="setting-row">
                <div style="display:flex;align-items:center;gap:0.55rem;min-width:0;flex:1">
                  <span class="acc-provider-badge">${providerIconSvg(inferAccountProvider(a), 16)}</span>
                  <div class="acc-texts"><span class="acc-name">${esc(a.name || a.email)}</span><span class="acc-email">${esc(a.email)}</span></div>
                </div>
                <div style="display:flex;align-items:center;gap:0.45rem;flex-shrink:0">
                  ${catChip}
                  <button type="button" class="btn btn-sm" data-edit="${a.id}">${esc(t('editAccount'))}</button>
                </div>
              </div>`;
            }).join('');
        c.querySelectorAll('[data-edit]').forEach((b) => {
          b.onclick = () => { const acc = state.accounts.find((x) => x.id === b.dataset.edit); if (acc) openEditAccountModal(acc); };
        });
      }

      const foot = $('#modal-foot'); foot.classList.remove('hidden');
      foot.innerHTML = `<button type="button" class="btn" id="m-cancel">${t('cancel')}</button><button type="button" class="btn btn-primary" id="m-save">${t('save')}</button>`;
      modalOnCancel = () => {
        if (!saved) {
          const changedLimit = orig.syncLimit !== state.settings.syncLimit;
          state.settings = orig;
          applyVisualSettings();
          renderSidebar();
          if (changedLimit) loadMessages();
          if (state.activeDetail) renderReader(state.activeDetail);
        }
      };
      $('#m-cancel').onclick = closeModal;
      $('#m-save').onclick = async () => {
        saved = true;
        const changedLimit = orig.syncLimit !== state.settings.syncLimit;
        pendingSettingsSave++;
        try {
          const next = await api('/api/settings', { method: 'PUT', body: JSON.stringify(state.settings) });
          state.settings = next;
        } finally {
          pendingSettingsSave = Math.max(0, pendingSettingsSave - 1);
        }
        applyVisualSettings();
        if (changedLimit) await loadMessages();
        toast('设置已保存', 'success');
        closeModal();
      };
    };
    renderTab();
  }

  // ==================== Pane Resizing ====================
  function bindResizer(handleId, varName, min, max, isSidebar) {
    const handle = $(handleId);
    handle.addEventListener('mousedown', (e) => {
      e.preventDefault();
      handle.classList.add('active');
      const startX = e.clientX;
      const startW = isSidebar ? $('#sidebar').getBoundingClientRect().width : $('#list-pane').getBoundingClientRect().width;
      const onMove = (ev) => {
        const w = Math.max(min, Math.min(max, Math.round(startW + (ev.clientX - startX))));
        document.documentElement.style.setProperty(varName, `${w}px`);
        if (isSidebar) state.settings.sidebarWidth = w; else state.settings.listWidth = w;
      };
      const onUp = () => {
        handle.classList.remove('active');
        window.removeEventListener('mousemove', onMove);
        window.removeEventListener('mouseup', onUp);
        api('/api/settings', { method: 'PUT', body: JSON.stringify(state.settings) }).catch(() => {});
      };
      window.addEventListener('mousemove', onMove);
      window.addEventListener('mouseup', onUp);
    });
  }

  // ==================== Bootstrap & SSE ====================
  async function refreshBootstrap(keepView = true) {
    const data = await api('/api/bootstrap');
    state.categories = data.categories || [];
    state.accounts = data.accounts || [];
    state.folders = data.folders || [];
    if (pendingSettingsSave === 0 && state.activeModal !== 'settings') {
      state.settings = { ...state.settings, ...(data.settings || {}) };
    }
    state.oauthConfigured = data.oauthConfigured || { google: false, microsoft: false };
    state.syncing = new Set(data.syncingAccounts || []);
    state.dataDir = data.dataDir || '';
    applyVisualSettings();
    renderSidebar();
    if (!keepView) {
      renderReaderEmpty();
      await loadMessages();
    }
  }

  function initSSE() {
    const es = new EventSource('/api/events');
    es.addEventListener('sync_status', (e) => {
      const p = JSON.parse(e.data || '{}');
      if (p.syncing) state.syncing.add(p.accountId); else state.syncing.delete(p.accountId);
      if (p.stage === 'error' && p.error) toast(p.error, 'error');
      updateSyncFooter();
      if (sseSyncTimer) clearTimeout(sseSyncTimer);
      sseSyncTimer = setTimeout(() => { refreshBootstrap(true).catch(() => {}); }, 220);
    });
    es.addEventListener('messages_updated', () => {
      if (sseMsgTimer) clearTimeout(sseMsgTimer);
      sseMsgTimer = setTimeout(async () => {
        await refreshBootstrap(true).catch(() => {});
        await loadMessages();
      }, 220);
    });
    es.addEventListener('oauth_started', (e) => {
      const p = JSON.parse(e.data || '{}');
      state.oauthFlow = { state: 'pending', provider: p.provider || '', authUrl: p.authUrl || '', error: '' };
      if (state.activeModal === 'addAccount') renderAddAccountModal();
    });
    es.addEventListener('oauth_success', async (e) => {
      const p = JSON.parse(e.data || '{}');
      state.oauthFlow = { state: 'idle', provider: '', authUrl: '', error: '' };
      toast(`已登录 ${p.email || ''}`, 'success');
      await refreshBootstrap(true);
      if (p.account && p.account.id) syncAccount(p.account.id);
      if (state.activeModal === 'addAccount') closeModal();
    });
    es.addEventListener('oauth_error', (e) => {
      const p = JSON.parse(e.data || '{}');
      state.oauthFlow = { state: 'error', provider: p.provider || '', authUrl: '', error: p.error || '授权失败' };
      if (state.activeModal === 'addAccount') renderAddAccountModal();
    });
    es.addEventListener('oauth_cancelled', () => {
      state.oauthFlow = { state: 'idle', provider: '', authUrl: '', error: '' };
      if (state.activeModal === 'addAccount') renderAddAccountModal();
    });
  }

  // ==================== Event Bindings & Keyboard Shortcuts ====================
  function bindEvents() {
    $('#btn-compose').onclick = () => openComposeModal('new');
    $('#btn-add-account').onclick = () => openAddAccountModal();
    $('#btn-new-cat').onclick = () => openNewCategoryModal();
    $('#btn-all-inbox').onclick = () => selectView('all', '', t('allInboxes'));
    $('#btn-sync-all').onclick = syncAll;
    $('#btn-mark-all-read').onclick = () => markAllRead(state.view.scope, state.view.id, state.view.scope === 'all' ? t('allInboxes') : (state.view.title || ''));
    $('#btn-list-sync').onclick = () => {
      if (state.view.scope === 'account') syncAccount(state.view.id);
      else if (state.view.scope === 'category') {
        state.accounts.filter((a) => effectiveCatId(a) === state.view.id).forEach((a) => state.syncing.add(a.id));
        updateSyncFooter();
        renderSidebar();
        api(`/api/categories/${state.view.id}/sync`, { method: 'POST' }).catch((e) => toast(e.message, 'error'));
      } else if (state.view.scope === 'folder') {
        const f = state.folders.find((x) => x.id === state.view.id);
        if (f && f.accountId) syncAccount(f.accountId);
      } else syncAll();
    };
    $('#btn-list-sort').onclick = () => { state.sort = state.sort === 'newest' ? 'oldest' : 'newest'; loadMessages(); };
    $('#btn-open-settings').onclick = openSettingsModal;
    $('#btn-theme-quick').onclick = async () => {
      const next = isDarkResolved(state.settings.theme) ? 'light' : 'dark';
      state.settings.theme = next;
      applyVisualSettings();
      if (state.activeDetail) renderReader(state.activeDetail);
      await api('/api/settings', { method: 'PUT', body: JSON.stringify(state.settings) }).catch(() => {});
    };

    $('#filter-seg').querySelectorAll('.seg-btn').forEach((btn) => {
      btn.onclick = () => {
        setFilter(btn.dataset.filter);
        loadMessages();
      };
    });

    let searchTimer = null;
    $('#search-input').oninput = (e) => {
      const v = e.target.value;
      $('#btn-search-clear').classList.toggle('hidden', !v);
      if (searchTimer) clearTimeout(searchTimer);
      searchTimer = setTimeout(() => { state.query = v.trim(); loadMessages(); }, 250);
    };
    $('#btn-search-clear').onclick = () => {
      $('#search-input').value = ''; state.query = '';
      $('#btn-search-clear').classList.add('hidden');
      loadMessages();
    };

    $('#bulk-read').onclick = async () => { const ids = [...state.checkedIds]; state.checkedIds.clear(); await triage('read', ids); };
    $('#bulk-unread').onclick = async () => { const ids = [...state.checkedIds]; state.checkedIds.clear(); await triage('unread', ids); };
    $('#bulk-archive').onclick = () => triage('archive', [...state.checkedIds]);
    $('#bulk-trash').onclick = () => triage('trash', [...state.checkedIds]);
    $('#bulk-clear').onclick = () => { state.checkedIds.clear(); renderMessageList(); };

    $('#act-reply').onclick = () => state.activeDetail && openComposeModal('reply', state.activeDetail);
    $('#act-reply-all').onclick = () => state.activeDetail && openComposeModal('replyAll', state.activeDetail);
    $('#act-forward').onclick = () => state.activeDetail && openComposeModal('forward', state.activeDetail);
    $('#act-toggle-read').onclick = () => state.activeDetail && triage(state.activeDetail.isRead ? 'unread' : 'read', [state.activeDetail.id]);
    $('#act-toggle-star').onclick = () => state.activeDetail && triage(state.activeDetail.isStarred ? 'unstar' : 'star', [state.activeDetail.id]);
    $('#act-archive').onclick = () => state.activeDetail && triage('archive', [state.activeDetail.id]);
    $('#act-trash').onclick = () => state.activeDetail && triage('trash', [state.activeDetail.id]);
    $('#act-toggle-dark-body').onclick = () => {
      if (!state.activeDetail) return;
      const d = state.activeDetail;
      const cur = state.darkBodyOverride.has(d.id) ? state.darkBodyOverride.get(d.id) : state.settings.darkMailContent;
      state.darkBodyOverride.set(d.id, !cur);
      renderReader(d);
    };

    $('#modal-close').onclick = closeModal;
    $('#modal-backdrop').onclick = (e) => { if (e.target === $('#modal-backdrop')) closeModal(); };
    document.addEventListener('click', (e) => { if (!e.target.closest('#ctx-menu')) hideCtxMenu(); });

    bindResizer('#resizer-sidebar', '--sidebar-w', 190, 380, true);
    bindResizer('#resizer-list', '--list-w', 260, 560, false);
    bindUncatDropZone($('#uncat-container'));

    window.addEventListener('keydown', (e) => {
      if (e.key === 'Escape') { hideCtxMenu(); if (state.activeModal) closeModal(); return; }
      const tag = (e.target && e.target.tagName) || '';
      if (['INPUT', 'TEXTAREA', 'SELECT'].includes(tag) || e.target?.isContentEditable || state.activeModal) return;
      if (e.key === '/') { e.preventDefault(); $('#search-input').focus(); }
      else if (e.key === 'c' || e.key === 'C') openComposeModal('new');
      else if ((e.key === 'r' || e.key === 'R') && state.activeDetail) openComposeModal('reply', state.activeDetail);
      else if ((e.key === 'e' || e.key === 'E') && state.activeDetail) triage('archive', [state.activeDetail.id]);
      else if (e.key === '#' && state.activeDetail) triage('trash', [state.activeDetail.id]);
      else if (e.key === 'j' || e.key === 'k') {
        if (!state.messages.length) return;
        const idx = state.messages.findIndex((m) => m.id === state.selectedMsgId);
        const nextIdx = e.key === 'j' ? Math.min(state.messages.length - 1, idx + 1) : Math.max(0, idx - 1);
        openMessage(state.messages[nextIdx].id);
      }
    });

    if (window.matchMedia) {
      window.matchMedia('(prefers-color-scheme: dark)').addEventListener('change', () => {
        if (state.settings.theme === 'system') applyVisualSettings();
      });
    }
    setInterval(updateSyncFooter, 30000);
  }

  (async () => {
    bindEvents();
    await refreshBootstrap(false);
    initSSE();
  })();
})();
