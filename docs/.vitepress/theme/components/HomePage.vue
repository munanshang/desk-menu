<script setup>
import { withBase } from 'vitepress'

const repository = 'https://github.com/munanshang/desk-menu'
const latestRelease = `${repository}/releases/latest`
const logoSrc = withBase('/logo.png')
const year = new Date().getFullYear()

const demoApps = [
  { name: '浏览器', tag: '工具', desc: '浏览网页', tone: 'blue', icon: 'globe', active: true },
  { name: '音乐', tag: '影音', desc: '播放器', tone: 'apricot', icon: 'music' },
  { name: '笔记', tag: '软件', desc: '记录灵感', tone: 'sage', icon: 'note' },
  { name: '相册', tag: '影音', desc: '整理照片', tone: 'rose', icon: 'photo' },
  { name: '日历', tag: '工具', desc: '安排日程', tone: 'plum', icon: 'calendar' },
  { name: '阅读', tag: '软件', desc: '我的书架', tone: 'honey', icon: 'book' }
]

const demoNav = [
  { label: '全部应用', count: '24', active: true },
  { label: '腾讯应用宝', count: '2' },
  { label: '游戏休闲', count: '4' },
  { label: '日常软件', count: '9' },
  { label: '实用工具', count: '5' },
  { label: '影音娱乐', count: '3' }
]

const features = [
  {
    glyph: '搜',
    tone: 'apricot',
    title: '找应用，不用翻菜单',
    text: '支持中文名称、拼音首字母和模糊搜索。按下 Ctrl + K，输入几个字母就能找到并启动。'
  },
  {
    glyph: '整',
    tone: 'sage',
    title: '桌面与应用自动归位',
    text: '汇总开始菜单、桌面和自定义目录，自动过滤安装器、重复入口与无关组件，列表始终清爽。'
  },
  {
    glyph: '色',
    tone: 'rose',
    title: '五套暖色主题',
    text: '暖杏橙、鼠尾草、雾霾蓝、豆沙红、丁香紫。柔和底色与暖棕文字，让桌面多一点家的感觉。'
  },
  {
    glyph: '加',
    tone: 'blue',
    title: '需要的应用，随时添进来',
    text: '顶部“添加应用”直接弹窗，填写名称、选择分类、浏览程序路径；也支持手动目录和腾讯应用宝 APK。'
  },
  {
    glyph: '托',
    tone: 'honey',
    title: '安静地待在系统托盘',
    text: '关闭窗口后驻留系统托盘，左键恢复、右键退出。开机默认自动启动，并在托盘后台安静等候。'
  },
  {
    glyph: '新',
    tone: 'plum',
    title: '更新进度，清清楚楚',
    text: '启动时只检查新版本。点击版本号右侧的“新版本”，在进度窗口内下载、校验，完成后重启更新。'
  }
]

const steps = [
  {
    number: '01',
    title: '下载并安装',
    text: '前往 GitHub Releases 下载最新版 Windows 安装程序，双击运行向导。默认安装到当前用户目录，不需要管理员权限。'
  },
  {
    number: '02',
    title: '打开，它就准备好了',
    text: '首次启动会自动扫描开始菜单、桌面与常用应用。点一下卡片启动，右键可以打开程序所在目录。'
  },
  {
    number: '03',
    title: '之后交给它就好',
    text: '把常用的应用点上星标。开机后它在托盘安静待命，需要时轻点图标，桌面就回到手边。'
  }
]
</script>

<template>
  <div class="dm-home">
    <section class="dm-hero">
      <div class="dm-container dm-hero-grid">
        <div class="dm-hero-copy">
          <p class="dm-eyebrow">
            <span class="dm-eyebrow-dot"></span>
            为 Windows 打造的家庭桌面启动器
          </p>
          <h1>
            把常用应用，
            <br />
            <span>放在最顺手的位置。</span>
          </h1>
          <p class="dm-lead">
            Desk Menu 把散落在开始菜单和桌面上的应用，收进一个温暖、整洁的启动台。
            找得到、点得开，让每一次打开都简单一点。
          </p>

          <div class="dm-hero-actions">
            <a
              class="dm-button dm-button--primary"
              :href="latestRelease"
              target="_blank"
              rel="noopener noreferrer"
            >
              <svg viewBox="0 0 24 24" aria-hidden="true">
                <path d="M12 3v12m0 0 4.5-4.5M12 15l-4.5-4.5M5 20h14" />
              </svg>
              下载最新版
            </a>
            <a class="dm-button dm-button--ghost" :href="withBase('/guide/getting-started')">
              查看使用指南
              <svg viewBox="0 0 24 24" aria-hidden="true">
                <path d="M5 12h14m-5-5 5 5-5 5" />
              </svg>
            </a>
          </div>

          <ul class="dm-meta" aria-label="应用特点">
            <li>Windows 10 / 11</li>
            <li>安装即用</li>
            <li>免费开源</li>
          </ul>
        </div>

        <div class="dm-visual">
          <div class="dm-window" role="img" aria-label="Desk Menu 暖色桌面启动器界面示意">
            <div class="dm-window-top">
              <div class="dm-mock-brand">
                <img :src="logoSrc" alt="" width="30" height="30" />
                <div>
                  <strong>DESK MENU</strong>
                  <small>HOME · APP LAUNCHER</small>
                </div>
              </div>
              <div class="dm-search">
                <svg viewBox="0 0 24 24" aria-hidden="true">
                  <circle cx="10.8" cy="10.8" r="6.4" />
                  <path d="m16 16 4.3 4.3" />
                </svg>
                <span>搜索应用、软件，或输入拼音首字母…</span>
                <kbd>Ctrl K</kbd>
              </div>
              <div class="dm-clock">
                <strong>09:30</strong>
                <small>周四 · 清晨</small>
              </div>
              <div class="dm-window-dots" aria-hidden="true">
                <i></i><i></i><i></i>
              </div>
            </div>

            <div class="dm-window-body">
              <aside class="dm-mock-side">
                <span class="dm-side-caption">分类导航</span>
                <div
                  v-for="item in demoNav"
                  :key="item.label"
                  class="dm-side-item"
                  :class="{ active: item.active }"
                >
                  <i aria-hidden="true"></i>
                  <span>{{ item.label }}</span>
                  <b>{{ item.count }}</b>
                </div>
                <div class="dm-side-separator"></div>
                <div class="dm-side-item dm-side-settings">
                  <i aria-hidden="true"></i>
                  <span>设置与目录</span>
                </div>
                <div class="dm-side-version">
                  v1.0
                  <span>新版本</span>
                </div>
              </aside>

              <main class="dm-mock-main">
                <div class="dm-mock-heading">
                  <div>
                    <span class="dm-title-mark"></span>
                    <h3>全部应用</h3>
                    <small>24</small>
                  </div>
                  <span class="dm-add-app">＋ 添加应用</span>
                </div>

                <div class="dm-app-grid">
                  <div
                    v-for="app in demoApps"
                    :key="app.name"
                    class="dm-app"
                    :class="['dm-tone-' + app.tone, { active: app.active }]"
                  >
                    <div class="dm-app-tile">
                      <svg v-if="app.icon === 'globe'" viewBox="0 0 24 24" aria-hidden="true">
                        <circle cx="12" cy="12" r="8.4" />
                        <path d="M3.8 12h16.4M12 3.6c3.1 3 3.1 13.8 0 16.8M12 3.6c-3.1 3-3.1 13.8 0 16.8" />
                      </svg>
                      <svg v-else-if="app.icon === 'music'" viewBox="0 0 24 24" aria-hidden="true">
                        <path d="M9 17V6l10-2v11" />
                        <circle cx="6.5" cy="17" r="2.5" />
                        <circle cx="16.5" cy="15" r="2.5" />
                      </svg>
                      <svg v-else-if="app.icon === 'note'" viewBox="0 0 24 24" aria-hidden="true">
                        <rect x="5" y="3.5" width="14" height="17" rx="3" />
                        <path d="M9 8h6M9 12h6M9 16h3.5" />
                      </svg>
                      <svg v-else-if="app.icon === 'photo'" viewBox="0 0 24 24" aria-hidden="true">
                        <rect x="3.5" y="4.5" width="17" height="15" rx="3" />
                        <circle cx="9" cy="9.5" r="1.7" />
                        <path d="m5 17 4.6-4.2 3.2 2.8 2-1.8 4.2 3.8" />
                      </svg>
                      <svg v-else-if="app.icon === 'calendar'" viewBox="0 0 24 24" aria-hidden="true">
                        <rect x="3.5" y="5" width="17" height="15" rx="3" />
                        <path d="M7.5 3v4M16.5 3v4M3.5 10h17M8 14h.01M12 14h.01M16 14h.01M8 17h.01M12 17h.01" />
                      </svg>
                      <svg v-else viewBox="0 0 24 24" aria-hidden="true">
                        <path d="M12 6.2C10.3 4.5 7.5 4.2 4.5 5v13c3-.8 5.8-.5 7.5 1.2 1.7-1.7 4.5-2 7.5-1.2V5c-3-.8-5.8-.5-7.5 1.2Zm0 0v13" />
                      </svg>
                    </div>
                    <strong>{{ app.name }}</strong>
                    <div class="dm-app-meta">
                      <span>{{ app.tag }}</span>
                      <small>{{ app.desc }}</small>
                    </div>
                    <svg class="dm-app-star" viewBox="0 0 24 24" aria-hidden="true">
                      <path d="m12 3.8 2.5 5.1 5.6.8-4.1 4 1 5.6-5-2.6-5 2.6 1-5.6-4.1-4 5.6-.8L12 3.8Z" />
                    </svg>
                  </div>
                </div>
              </main>
            </div>
          </div>

          <div class="dm-float dm-float--top" aria-hidden="true">
            <span class="dm-float-icon">
              <svg viewBox="0 0 24 24"><path d="m5 12.5 4.3 4.3L19 7" /></svg>
            </span>
            <div><strong>自动整理完成</strong><small>24 个应用已就绪</small></div>
          </div>
          <div class="dm-float dm-float--bottom" aria-hidden="true">
            <span class="dm-float-dot"></span>
            托盘常驻 · 开机自启
          </div>
        </div>
      </div>
    </section>

    <section id="features" class="dm-features">
      <div class="dm-container">
        <div class="dm-section-head">
          <p class="dm-kicker">为日常而设计</p>
          <h2>小工具，也可以有温度。</h2>
          <p>
            没有复杂的配置，也不需要学习成本。Desk Menu 把需要的功能放在刚刚好的位置。
          </p>
        </div>

        <div class="dm-feature-grid">
          <article v-for="feature in features" :key="feature.title" class="dm-feature">
            <span class="dm-feature-glyph" :class="'dm-tone-' + feature.tone">{{ feature.glyph }}</span>
            <h3>{{ feature.title }}</h3>
            <p>{{ feature.text }}</p>
          </article>
        </div>
      </div>
    </section>

    <section class="dm-steps-section">
      <div class="dm-container">
        <div class="dm-section-head dm-section-head--left">
          <p class="dm-kicker">轻松上手</p>
          <h2>从安装，到顺手，<br />只需要几分钟。</h2>
          <p>不需要阅读长篇说明，打开它就能用。</p>
        </div>

        <div class="dm-steps">
          <article v-for="step in steps" :key="step.number" class="dm-step">
            <span class="dm-step-number">{{ step.number }}</span>
            <h3>{{ step.title }}</h3>
            <p>{{ step.text }}</p>
          </article>
        </div>
      </div>
    </section>

    <section class="dm-cta-section">
      <div class="dm-container">
        <div class="dm-cta">
          <div class="dm-cta-copy">
            <p class="dm-kicker">免费 · 开源 · 为 Windows 而生</p>
            <h2>把桌面，变成顺手的样子。</h2>
            <p>
              从 GitHub Releases 获取最新版安装程序。安装、打开，然后让每天常用的应用离你更近一点。
            </p>
          </div>
          <div class="dm-cta-actions">
            <a
              class="dm-button dm-button--light"
              :href="latestRelease"
              target="_blank"
              rel="noopener noreferrer"
            >
              <svg viewBox="0 0 24 24" aria-hidden="true">
                <path d="M12 3v12m0 0 4.5-4.5M12 15l-4.5-4.5M5 20h14" />
              </svg>
              下载最新版
            </a>
            <a class="dm-button dm-button--outline-light" :href="withBase('/guide/getting-started')">
              阅读上手指南
            </a>
          </div>
        </div>
      </div>
    </section>

    <footer class="dm-footer">
      <div class="dm-container dm-footer-inner">
        <div class="dm-footer-brand">
          <img :src="logoSrc" alt="" width="36" height="36" />
          <div>
            <strong>Desk Menu</strong>
            <small>把常用应用，放在最顺手的位置。</small>
          </div>
        </div>
        <nav class="dm-footer-links" aria-label="页脚导航">
          <a :href="withBase('/guide/getting-started')">使用指南</a>
          <a :href="withBase('/guide/features')">功能一览</a>
          <a :href="withBase('/download')">下载</a>
          <a :href="repository" target="_blank" rel="noopener noreferrer">GitHub</a>
        </nav>
        <small class="dm-footer-copy">© {{ year }} Desk Menu · MIT License</small>
      </div>
    </footer>
  </div>
</template>

<style scoped>
.dm-home {
  --dm-paper: #fffdf9;
  --dm-paper-soft: #fbf4e9;
  --dm-cream: #f8f2e9;
  --dm-ink: #30231d;
  --dm-ink-soft: #675348;
  --dm-muted: #8d796d;
  --dm-line: rgba(116, 75, 50, 0.14);
  --dm-accent: #b75b37;
  --dm-accent-deep: #9f4828;
  --dm-apricot: #e7a365;
  overflow: hidden;
  color: var(--dm-ink);
  background: var(--dm-cream);
  font-family: Inter, "Segoe UI", "Microsoft YaHei UI", "PingFang SC", sans-serif;
}

.dm-home *,
.dm-home *::before,
.dm-home *::after {
  box-sizing: border-box;
}

.dm-home a {
  text-decoration: none;
}

.dm-container {
  width: min(1240px, calc(100% - 48px));
  margin: 0 auto;
}

.dm-hero {
  position: relative;
  isolation: isolate;
  padding: 92px 0 108px;
  background:
    radial-gradient(ellipse 56% 62% at 86% 30%, rgba(241, 190, 132, 0.35), transparent 68%),
    radial-gradient(ellipse 42% 56% at 3% 95%, rgba(229, 160, 107, 0.2), transparent 70%),
    linear-gradient(180deg, #fcf8f1 0%, #f9f2e8 100%);
}

.dm-hero::before {
  position: absolute;
  z-index: -1;
  inset: 0;
  background-image: radial-gradient(rgba(132, 87, 55, 0.13) 1px, transparent 1px);
  background-size: 24px 24px;
  mask-image: linear-gradient(110deg, transparent 0%, black 38%, transparent 82%);
  content: "";
  opacity: 0.55;
  pointer-events: none;
}

.dm-hero-grid {
  display: grid;
  grid-template-columns: minmax(0, 1fr) minmax(0, 0.92fr);
  gap: 46px;
  align-items: center;
}

.dm-eyebrow {
  display: inline-flex;
  align-items: center;
  gap: 9px;
  margin: 0 0 24px;
  padding: 8px 13px 8px 12px;
  border: 1px solid rgba(183, 91, 55, 0.18);
  border-radius: 999px;
  color: #845039;
  background: rgba(255, 253, 249, 0.78);
  box-shadow: 0 4px 16px rgba(120, 73, 43, 0.05);
  font-size: 12.5px;
  font-weight: 650;
  letter-spacing: 0.04em;
}

.dm-eyebrow-dot {
  width: 7px;
  height: 7px;
  border-radius: 50%;
  background: var(--dm-accent);
  box-shadow: 0 0 0 4px rgba(183, 91, 55, 0.13);
}

.dm-hero h1 {
  margin: 0;
  color: var(--dm-ink);
  font-size: clamp(2.7rem, 4.35vw, 3.85rem);
  font-weight: 800;
  letter-spacing: -0.035em;
  line-height: 1.19;
}

.dm-hero h1 span {
  display: inline-block;
  white-space: nowrap;
  color: #b85632;
  background: linear-gradient(112deg, #a64828 2%, #cd713c 56%, #dd9a4e 100%);
  background-clip: text;
  -webkit-background-clip: text;
  -webkit-text-fill-color: transparent;
}

.dm-lead {
  max-width: 515px;
  margin: 25px 0 0;
  color: var(--dm-ink-soft);
  font-size: 17px;
  line-height: 1.9;
}

.dm-hero-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 12px;
  margin-top: 31px;
}

.dm-button {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 9px;
  min-height: 50px;
  padding: 0 22px;
  border: 1px solid transparent;
  border-radius: 14px;
  font-size: 14.5px;
  font-weight: 700;
  letter-spacing: 0.01em;
  transition:
    transform 0.2s ease,
    box-shadow 0.2s ease,
    background 0.2s ease,
    border-color 0.2s ease;
}

.dm-button svg {
  width: 18px;
  height: 18px;
  fill: none;
  stroke: currentColor;
  stroke-linecap: round;
  stroke-linejoin: round;
  stroke-width: 1.8;
}

.dm-button--primary {
  color: #fffaf4;
  background: linear-gradient(135deg, #b95733, #c76d3e);
  box-shadow: 0 12px 27px -10px rgba(159, 72, 40, 0.6);
}

.dm-button--primary:hover {
  color: #fff;
  background: linear-gradient(135deg, #aa4e2c, #bc6035);
  box-shadow: 0 16px 30px -10px rgba(159, 72, 40, 0.65);
  transform: translateY(-2px);
}

.dm-button--ghost {
  border-color: rgba(102, 72, 51, 0.2);
  color: #553b2d;
  background: rgba(255, 253, 249, 0.7);
}

.dm-button--ghost:hover {
  border-color: rgba(183, 91, 55, 0.36);
  color: var(--dm-accent-deep);
  background: #fffdf9;
  transform: translateY(-2px);
}

.dm-button--ghost svg {
  width: 16px;
  height: 16px;
  transition: transform 0.2s ease;
}

.dm-button--ghost:hover svg {
  transform: translateX(3px);
}

.dm-meta {
  display: flex;
  flex-wrap: wrap;
  gap: 9px 21px;
  margin: 25px 0 0;
  padding: 0;
  color: var(--dm-muted);
  font-size: 12.5px;
  list-style: none;
}

.dm-meta li {
  display: inline-flex;
  align-items: center;
  gap: 7px;
}

.dm-meta li::before {
  width: 4px;
  height: 4px;
  border-radius: 50%;
  background: #bf7b58;
  content: "";
}

/* Product illustration */
.dm-visual {
  position: relative;
  min-width: 0;
  perspective: 1200px;
}

.dm-window {
  position: relative;
  z-index: 1;
  overflow: hidden;
  border: 1px solid rgba(124, 81, 52, 0.2);
  border-radius: 22px;
  background: #fffaf2;
  box-shadow:
    0 36px 80px -34px rgba(102, 57, 31, 0.46),
    0 16px 30px -20px rgba(102, 57, 31, 0.22);
  transform: rotate(0.45deg);
  transition: transform 0.45s ease;
}

.dm-visual:hover .dm-window {
  transform: rotate(0deg) translateY(-4px);
}

.dm-window-top {
  display: flex;
  align-items: center;
  gap: 14px;
  height: 54px;
  padding: 0 17px;
  border-bottom: 1px solid rgba(124, 81, 52, 0.12);
  background: #fffcf7;
}

.dm-mock-brand {
  display: flex;
  flex: 0 0 auto;
  align-items: center;
  gap: 8px;
}

.dm-mock-brand img {
  border-radius: 9px;
}

.dm-mock-brand div {
  display: flex;
  flex-direction: column;
  line-height: 1.2;
}

.dm-mock-brand strong {
  color: #493025;
  font-size: 11px;
  font-weight: 800;
  letter-spacing: 0.13em;
}

.dm-mock-brand small {
  margin-top: 3px;
  color: #a38a79;
  font-size: 6.5px;
  font-weight: 650;
  letter-spacing: 0.1em;
}

.dm-search {
  display: flex;
  flex: 1;
  align-items: center;
  gap: 7px;
  min-width: 0;
  height: 31px;
  padding: 0 8px 0 10px;
  border: 1px solid rgba(183, 91, 55, 0.3);
  border-radius: 9px;
  color: #9b8678;
  background: #fffdf9;
  box-shadow: 0 2px 7px rgba(116, 75, 50, 0.035);
  font-size: 9px;
}

.dm-search svg {
  flex: 0 0 auto;
  width: 12px;
  height: 12px;
  fill: none;
  stroke: #a88d7b;
  stroke-linecap: round;
  stroke-width: 1.8;
}

.dm-search span {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.dm-search kbd {
  flex: 0 0 auto;
  margin-left: auto;
  padding: 2px 5px;
  border: 1px solid rgba(131, 98, 73, 0.17);
  border-radius: 4px;
  color: #9b8070;
  background: #fdf5e9;
  font-family: inherit;
  font-size: 7.5px;
}

.dm-clock {
  display: flex;
  flex: 0 0 auto;
  flex-direction: column;
  line-height: 1.2;
}

.dm-clock strong {
  color: #51372a;
  font-size: 12px;
  font-variant-numeric: tabular-nums;
  font-weight: 600;
}

.dm-clock small {
  margin-top: 3px;
  color: #a38a79;
  font-size: 6.5px;
}

.dm-window-dots {
  display: flex;
  flex: 0 0 auto;
  gap: 4px;
  padding-left: 2px;
}

.dm-window-dots i {
  width: 8px;
  height: 8px;
  border: 1px solid rgba(117, 85, 62, 0.35);
  border-radius: 50%;
}

.dm-window-dots i:last-child {
  border-color: transparent;
  background: rgba(183, 91, 55, 0.2);
  box-shadow: inset 0 0 0 2px #fffaf4, inset 0 0 0 3.2px rgba(133, 82, 52, 0.3);
}

.dm-window-body {
  display: flex;
  min-height: 374px;
}

.dm-mock-side {
  display: flex;
  flex: 0 0 132px;
  flex-direction: column;
  padding: 14px 10px 10px;
  border-right: 1px solid rgba(124, 81, 52, 0.12);
  background: #fcf4e8;
}

.dm-side-caption {
  margin: 0 7px 8px;
  color: #9b8475;
  font-size: 8px;
  font-weight: 700;
  letter-spacing: 0.08em;
}

.dm-side-item {
  display: flex;
  align-items: center;
  gap: 7px;
  height: 26px;
  padding: 0 7px;
  border-radius: 7px;
  color: #725c4d;
  font-size: 9.2px;
}

.dm-side-item > i {
  flex: 0 0 auto;
  width: 11px;
  height: 11px;
  border: 1.3px solid currentColor;
  border-radius: 3.5px;
  opacity: 0.7;
}

.dm-side-item:nth-of-type(2n) > i {
  border-radius: 50%;
}

.dm-side-item b {
  display: flex;
  align-items: center;
  justify-content: center;
  min-width: 20px;
  height: 15px;
  margin-left: auto;
  border-radius: 999px;
  color: #9b8170;
  background: rgba(120, 85, 60, 0.075);
  font-size: 7.5px;
  font-weight: 600;
}

.dm-side-item.active {
  color: #a64d2c;
  background: rgba(183, 91, 55, 0.135);
  box-shadow: inset 0 0 0 1px rgba(183, 91, 55, 0.22);
  font-weight: 700;
}

.dm-side-item.active > i {
  border-color: #c37852;
  background: rgba(183, 91, 55, 0.22);
}

.dm-side-item.active b {
  color: #fff9f2;
  background: #b95a36;
}

.dm-side-separator {
  height: 1px;
  margin: 10px 5px 8px;
  background: rgba(124, 81, 52, 0.11);
}

.dm-side-settings > i {
  border-radius: 50%;
  border-style: dotted;
}

.dm-side-version {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-top: auto;
  padding: 5px 6px 0;
  color: #9b8475;
  font-size: 8px;
  font-variant-numeric: tabular-nums;
}

.dm-side-version span {
  padding: 3px 5px;
  border: 1px solid rgba(183, 91, 55, 0.3);
  border-radius: 5px;
  color: #ad5433;
  background: rgba(255, 250, 242, 0.8);
  font-size: 7px;
  font-weight: 650;
}

.dm-mock-main {
  flex: 1;
  min-width: 0;
  padding: 16px 15px;
  background:
    radial-gradient(circle at 92% 12%, rgba(239, 193, 142, 0.19), transparent 35%),
    #fbf7ef;
}

.dm-mock-heading {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  margin-bottom: 12px;
}

.dm-mock-heading > div {
  display: flex;
  align-items: center;
  gap: 6px;
}

.dm-title-mark {
  width: 3px;
  height: 18px;
  border-radius: 3px;
  background: linear-gradient(#d5824f, #ae4d2c);
}

.dm-mock-heading h3 {
  margin: 0;
  color: #3f2b21;
  font-size: 18px;
  font-weight: 750;
  letter-spacing: -0.03em;
}

.dm-mock-heading small {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-width: 27px;
  height: 17px;
  border: 1px solid rgba(183, 91, 55, 0.18);
  border-radius: 999px;
  color: #a65232;
  background: rgba(183, 91, 55, 0.075);
  font-size: 8px;
}

.dm-add-app {
  display: inline-flex;
  align-items: center;
  height: 25px;
  padding: 0 9px;
  border-radius: 7px;
  color: #fff9f2;
  background: linear-gradient(135deg, #b95733, #c36a3d);
  box-shadow: 0 4px 9px rgba(164, 75, 40, 0.2);
  font-size: 8.5px;
  font-weight: 650;
  white-space: nowrap;
}

.dm-app-grid {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 9px;
}

.dm-app {
  position: relative;
  display: flex;
  min-width: 0;
  flex-direction: column;
  padding: 9px;
  border: 1px solid rgba(124, 81, 52, 0.13);
  border-radius: 12px;
  background: rgba(255, 253, 249, 0.94);
  box-shadow: 0 4px 12px rgba(104, 67, 44, 0.035);
}

.dm-app.active {
  border-color: rgba(183, 91, 55, 0.75);
  background: #fffdf9;
  box-shadow:
    0 0 0 1px rgba(183, 91, 55, 0.22),
    0 8px 18px -9px rgba(149, 74, 38, 0.3);
}

.dm-app-tile {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 54px;
  height: 54px;
  margin: 0 auto 8px;
  border: 1px solid rgba(255, 255, 255, 0.66);
  border-radius: 14px;
  color: var(--tone);
  background: linear-gradient(145deg, #fffaf2, var(--tone-soft));
  box-shadow:
    0 5px 12px rgba(96, 62, 38, 0.08),
    inset 0 0 0 3px rgba(255, 255, 255, 0.35);
}

.dm-app-tile svg {
  width: 28px;
  height: 28px;
  fill: none;
  stroke: currentColor;
  stroke-linecap: round;
  stroke-linejoin: round;
  stroke-width: 1.65;
}

.dm-app > strong {
  overflow: hidden;
  color: #493327;
  font-size: 11.2px;
  font-weight: 700;
  line-height: 1.35;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.dm-app-meta {
  display: flex;
  align-items: center;
  gap: 4px;
  margin-top: 4px;
  min-width: 0;
}

.dm-app-meta span {
  flex: 0 0 auto;
  padding: 1px 4px;
  border: 1px solid rgba(120, 84, 58, 0.14);
  border-radius: 4px;
  color: #8e6a51;
  background: #fbf2e4;
  font-size: 6.8px;
}

.dm-app-meta small {
  overflow: hidden;
  color: #9a8577;
  font-size: 7px;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.dm-app-star {
  position: absolute;
  top: 9px;
  right: 9px;
  width: 10px;
  height: 10px;
  fill: none;
  stroke: #a78e7c;
  stroke-linejoin: round;
  stroke-width: 1.5;
}

.dm-tone-blue {
  --tone: #5486c1;
  --tone-soft: #e6effa;
}

.dm-tone-apricot {
  --tone: #bd7444;
  --tone-soft: #fce9d2;
}

.dm-tone-sage {
  --tone: #6e9473;
  --tone-soft: #e5f0e3;
}

.dm-tone-rose {
  --tone: #b7737b;
  --tone-soft: #f9e6e4;
}

.dm-tone-plum {
  --tone: #987490;
  --tone-soft: #f1e6f1;
}

.dm-tone-honey {
  --tone: #c08a3e;
  --tone-soft: #fcf0d4;
}

.dm-float {
  position: absolute;
  z-index: 2;
  display: flex;
  align-items: center;
  border: 1px solid rgba(124, 81, 52, 0.13);
  color: #4c3427;
  background: rgba(255, 253, 248, 0.95);
  box-shadow: 0 14px 32px -14px rgba(91, 52, 29, 0.3);
  backdrop-filter: blur(12px);
}

.dm-float--top {
  top: -23px;
  right: -12px;
  gap: 9px;
  padding: 9px 15px 9px 10px;
  border-radius: 14px;
}

.dm-float-icon {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 29px;
  height: 29px;
  border-radius: 9px;
  color: #fff;
  background: linear-gradient(135deg, #77a67a, #5e9064);
}

.dm-float-icon svg {
  width: 16px;
  height: 16px;
  fill: none;
  stroke: currentColor;
  stroke-linecap: round;
  stroke-linejoin: round;
  stroke-width: 2;
}

.dm-float--top div {
  display: flex;
  flex-direction: column;
  line-height: 1.35;
}

.dm-float--top strong {
  font-size: 10.5px;
  font-weight: 750;
}

.dm-float--top small {
  color: var(--dm-muted);
  font-size: 8.5px;
}

.dm-float--bottom {
  bottom: -18px;
  left: 22px;
  gap: 8px;
  padding: 9px 14px;
  border-radius: 999px;
  color: #6e5141;
  font-size: 10.5px;
  font-weight: 650;
  letter-spacing: 0.02em;
}

.dm-float-dot {
  width: 7px;
  height: 7px;
  border-radius: 50%;
  background: #bd6d44;
  box-shadow: 0 0 0 3px rgba(189, 109, 68, 0.14);
}

/* Shared section title */
.dm-section-head {
  max-width: 720px;
  margin: 0 auto 48px;
  text-align: center;
}

.dm-section-head--left {
  margin-right: 0;
  margin-left: 0;
  text-align: left;
}

.dm-kicker {
  margin: 0 0 13px;
  color: var(--dm-accent);
  font-size: 12px;
  font-weight: 750;
  letter-spacing: 0.14em;
  text-transform: uppercase;
}

.dm-section-head h2 {
  margin: 0;
  color: #34241d;
  font-size: clamp(2rem, 3vw, 2.8rem);
  font-weight: 780;
  letter-spacing: -0.03em;
  line-height: 1.3;
}

.dm-section-head > p:last-child {
  max-width: 590px;
  margin: 18px auto 0;
  color: var(--dm-ink-soft);
  font-size: 15.5px;
  line-height: 1.85;
}

.dm-section-head--left > p:last-child {
  margin-left: 0;
}

/* Features */
.dm-features {
  padding: 96px 0 100px;
  border-top: 1px solid rgba(124, 81, 52, 0.09);
  background:
    radial-gradient(ellipse 45% 48% at 100% 0%, rgba(239, 185, 132, 0.14), transparent 70%),
    #fffaf3;
}

.dm-feature-grid {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 18px;
}

.dm-feature {
  padding: 27px 27px 28px;
  border: 1px solid rgba(124, 81, 52, 0.12);
  border-radius: 20px;
  background: rgba(255, 253, 249, 0.84);
  box-shadow: 0 10px 25px -20px rgba(94, 57, 35, 0.25);
  transition:
    transform 0.24s ease,
    box-shadow 0.24s ease,
    border-color 0.24s ease;
}

.dm-feature:hover {
  border-color: rgba(183, 91, 55, 0.24);
  box-shadow: 0 24px 38px -25px rgba(110, 66, 38, 0.33);
  transform: translateY(-4px);
}

.dm-feature-glyph {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 45px;
  height: 45px;
  border: 1px solid rgba(255, 255, 255, 0.7);
  border-radius: 13px;
  color: var(--tone);
  background: var(--tone-soft);
  box-shadow: inset 0 0 0 2px rgba(255, 255, 255, 0.3);
  font-size: 17px;
  font-weight: 750;
}

.dm-feature h3 {
  margin: 18px 0 9px;
  color: #3d2a20;
  font-size: 16.5px;
  font-weight: 750;
  letter-spacing: -0.01em;
}

.dm-feature p {
  margin: 0;
  color: #756055;
  font-size: 13.5px;
  line-height: 1.85;
}

/* Steps */
.dm-steps-section {
  padding: 92px 0 90px;
  border-top: 1px solid rgba(124, 81, 52, 0.08);
  background: linear-gradient(180deg, #f9f2e8, #f6eee3);
}

.dm-steps {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 36px;
  margin-top: 46px;
}

.dm-step {
  position: relative;
  padding-top: 26px;
  border-top: 1px solid rgba(124, 81, 52, 0.19);
}

.dm-step::before {
  position: absolute;
  top: -3.5px;
  left: 0;
  width: 7px;
  height: 7px;
  border-radius: 50%;
  background: var(--dm-accent);
  box-shadow: 0 0 0 4px rgba(183, 91, 55, 0.12);
  content: "";
}

.dm-step-number {
  color: #c58058;
  font-size: 12px;
  font-weight: 750;
  letter-spacing: 0.12em;
}

.dm-step h3 {
  margin: 12px 0 10px;
  color: #3e2a20;
  font-size: 19px;
  font-weight: 750;
  letter-spacing: -0.02em;
}

.dm-step p {
  margin: 0;
  color: #715d52;
  font-size: 14px;
  line-height: 1.9;
}

/* Closing call to action */
.dm-cta-section {
  padding: 26px 0 98px;
  background: #f6eee3;
}

.dm-cta {
  position: relative;
  display: flex;
  overflow: hidden;
  align-items: center;
  justify-content: space-between;
  gap: 36px;
  padding: 55px 58px;
  border-radius: 30px;
  color: #fff9ef;
  background:
    radial-gradient(ellipse 42% 130% at 95% -10%, rgba(241, 176, 111, 0.29), transparent 66%),
    radial-gradient(ellipse 35% 100% at 0% 110%, rgba(206, 113, 67, 0.4), transparent 72%),
    linear-gradient(125deg, #3a2920 0%, #503024 46%, #6c3825 100%);
  box-shadow: 0 28px 60px -32px rgba(74, 38, 22, 0.6);
}

.dm-cta::before {
  position: absolute;
  inset: 0;
  background-image: radial-gradient(rgba(255, 225, 191, 0.2) 1px, transparent 1px);
  background-size: 21px 21px;
  mask-image: linear-gradient(90deg, transparent 20%, black);
  content: "";
  pointer-events: none;
}

.dm-cta > * {
  position: relative;
}

.dm-cta-copy {
  max-width: 590px;
}

.dm-cta .dm-kicker {
  margin-bottom: 13px;
  color: #f2bc8b;
}

.dm-cta h2 {
  margin: 0;
  color: #fff9ef;
  font-size: clamp(1.9rem, 3.1vw, 2.85rem);
  font-weight: 760;
  letter-spacing: -0.03em;
  line-height: 1.3;
}

.dm-cta-copy > p:last-child {
  margin: 16px 0 0;
  color: rgba(255, 239, 222, 0.76);
  font-size: 14px;
  line-height: 1.9;
}

.dm-cta-actions {
  display: flex;
  flex: 0 0 auto;
  flex-direction: column;
  gap: 10px;
  min-width: 168px;
}

.dm-button--light {
  color: #6e331f;
  background: #fff6e9;
  box-shadow: 0 10px 24px -10px rgba(0, 0, 0, 0.3);
}

.dm-button--light:hover {
  color: #5d2816;
  background: #fffdf8;
  transform: translateY(-2px);
}

.dm-button--outline-light {
  border-color: rgba(255, 232, 207, 0.24);
  color: #ffe7d0;
  background: rgba(255, 250, 241, 0.05);
}

.dm-button--outline-light:hover {
  border-color: rgba(255, 232, 207, 0.44);
  color: #fffaf1;
  background: rgba(255, 250, 241, 0.09);
}

/* Footer */
.dm-footer {
  padding: 34px 0;
  border-top: 1px solid rgba(255, 234, 211, 0.09);
  color: #e5d2c1;
  background: #2e211b;
}

.dm-footer-inner {
  display: flex;
  align-items: center;
  gap: 26px;
}

.dm-footer-brand {
  display: flex;
  align-items: center;
  gap: 10px;
}

.dm-footer-brand img {
  border-radius: 10px;
}

.dm-footer-brand div {
  display: flex;
  flex-direction: column;
  line-height: 1.35;
}

.dm-footer-brand strong {
  color: #fff6ed;
  font-size: 13.5px;
  font-weight: 700;
}

.dm-footer-brand small {
  margin-top: 2px;
  color: #bba391;
  font-size: 10.5px;
}

.dm-footer-links {
  display: flex;
  gap: 22px;
  margin-left: auto;
}

.dm-footer-links a {
  color: #d9c4b3;
  font-size: 12px;
  transition: color 0.2s ease;
}

.dm-footer-links a:hover {
  color: #fff4e6;
}

.dm-footer-copy {
  padding-left: 22px;
  border-left: 1px solid rgba(255, 234, 211, 0.15);
  color: #a58e7d;
  font-size: 10.5px;
  white-space: nowrap;
}

@media (max-width: 1060px) {
  .dm-hero-grid {
    gap: 34px;
  }

  .dm-hero h1 {
    font-size: clamp(2.25rem, 4vw, 3.1rem);
  }

  .dm-feature-grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }

  .dm-footer-inner {
    flex-wrap: wrap;
  }

  .dm-footer-copy {
    width: 100%;
    padding-left: 0;
    border-left: 0;
  }
}

@media (max-width: 900px) {
  .dm-hero {
    padding: 66px 0 86px;
  }

  .dm-hero-grid {
    grid-template-columns: 1fr;
    gap: 62px;
  }

  .dm-hero-copy {
    max-width: 660px;
  }

  .dm-hero h1 {
    font-size: clamp(2.6rem, 8vw, 4rem);
  }

  .dm-lead {
    max-width: 600px;
  }

  .dm-visual {
    width: min(100%, 650px);
    margin: 0 auto;
  }

  .dm-cta {
    align-items: flex-start;
    flex-direction: column;
    padding: 42px 36px;
  }

  .dm-cta-actions {
    flex-direction: row;
    flex-wrap: wrap;
  }
}

@media (max-width: 680px) {
  .dm-container {
    width: min(100% - 32px, 1180px);
  }

  .dm-hero {
    padding: 50px 0 68px;
  }

  .dm-eyebrow {
    margin-bottom: 18px;
    font-size: 11px;
  }

  .dm-hero h1 {
    font-size: clamp(1.8rem, 8.5vw, 2.6rem);
    letter-spacing: -0.04em;
  }

  .dm-lead {
    margin-top: 20px;
    font-size: 15.5px;
    line-height: 1.8;
  }

  .dm-hero-actions {
    margin-top: 25px;
  }

  .dm-button {
    min-height: 48px;
    padding: 0 18px;
    font-size: 13.5px;
  }

  .dm-hero-grid {
    gap: 54px;
  }

  .dm-visual {
    width: 100%;
  }

  .dm-window {
    border-radius: 17px;
    transform: none;
  }

  .dm-window:hover {
    transform: none;
  }

  .dm-window-top {
    gap: 8px;
    height: 47px;
    padding: 0 10px;
  }

  .dm-mock-brand small {
    display: none;
  }

  .dm-mock-brand strong {
    font-size: 9px;
  }

  .dm-mock-brand img {
    width: 25px;
    height: 25px;
  }

  .dm-search {
    height: 28px;
    padding: 0 7px;
    font-size: 0;
  }

  .dm-search kbd {
    display: none;
  }

  .dm-clock {
    display: none;
  }

  .dm-window-dots {
    margin-left: auto;
  }

  .dm-mock-side {
    display: none;
  }

  .dm-window-body {
    min-height: 0;
  }

  .dm-mock-main {
    padding: 12px 10px 11px;
  }

  .dm-mock-heading h3 {
    font-size: 16px;
  }

  .dm-app-grid {
    gap: 6px;
  }

  .dm-app {
    padding: 8px 6px 7px;
    border-radius: 10px;
  }

  .dm-app-tile {
    width: 43px;
    height: 43px;
    margin-bottom: 6px;
    border-radius: 12px;
  }

  .dm-app-tile svg {
    width: 23px;
    height: 23px;
  }

  .dm-app > strong {
    font-size: 10px;
  }

  .dm-app-meta small {
    display: none;
  }

  .dm-app-star {
    top: 6px;
    right: 6px;
    width: 8px;
    height: 8px;
  }

  .dm-float {
    display: none;
  }

  .dm-section-head {
    margin-bottom: 36px;
  }

  .dm-section-head h2 {
    font-size: 1.8rem;
  }

  .dm-section-head > p:last-child {
    margin-top: 14px;
    font-size: 14px;
  }

  .dm-features {
    padding: 68px 0 70px;
  }

  .dm-feature-grid {
    grid-template-columns: 1fr;
    gap: 12px;
  }

  .dm-feature {
    padding: 22px;
    border-radius: 17px;
  }

  .dm-steps-section {
    padding: 66px 0 64px;
  }

  .dm-steps {
    grid-template-columns: 1fr;
    gap: 30px;
    margin-top: 34px;
  }

  .dm-step h3 {
    font-size: 17px;
  }

  .dm-cta-section {
    padding: 14px 0 70px;
  }

  .dm-cta {
    gap: 28px;
    padding: 34px 24px;
    border-radius: 23px;
  }

  .dm-cta-actions {
    width: 100%;
    flex-direction: column;
  }

  .dm-footer {
    padding: 28px 0 24px;
  }

  .dm-footer-inner {
    gap: 20px;
  }

  .dm-footer-links {
    width: 100%;
    margin-left: 0;
    gap: 18px;
  }

  .dm-footer-copy {
    width: auto;
  }
}

@media (prefers-reduced-motion: reduce) {
  .dm-home *,
  .dm-home *::before,
  .dm-home *::after {
    scroll-behavior: auto !important;
    transition-duration: 0.01ms !important;
  }
}
</style>
