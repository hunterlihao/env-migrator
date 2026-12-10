import type { View } from "../App";
import { BoxIcon, RestoreIcon, EyeIcon, ArrowIcon, ShieldIcon } from "../components/icons";

interface Props {
  onNavigate: (v: View) => void;
}

export default function Home({ onNavigate }: Props) {
  return (
    <div className="home">
      <section className="hero">
        <div className="hero-badge">
          <ShieldIcon size={16} />
          <span>口令加密 · 便携单文件 · 跨机还原</span>
        </div>
        <h1>
          把 AI 配置与开发环境
          <br />
          装进一个迁移包
        </h1>
        <p>
          一键采集 AI 工具配置、系统环境变量、开发工具配置与自定义目录，
          打包加密后在任意 Windows 机器上交互式还原。
        </p>
      </section>

      <section className="cards">
        <button className="card card-primary" onClick={() => onNavigate("backup")}>
          <div className="card-icon">
            <BoxIcon size={26} />
          </div>
          <div className="card-body">
            <h3>备份迁移包</h3>
            <p>选择要迁移的内容，扫描敏感信息，加密打包为一个文件。</p>
          </div>
          <ArrowIcon size={20} className="card-arrow" />
        </button>

        <button className="card" onClick={() => onNavigate("restore")}>
          <div className="card-icon">
            <RestoreIcon size={26} />
          </div>
          <div className="card-body">
            <h3>还原迁移包</h3>
            <p>解密迁移包，预览差异后一键还原，覆盖前自动备份原文件。</p>
          </div>
          <ArrowIcon size={20} className="card-arrow" />
        </button>

        <button className="card" onClick={() => onNavigate("inspect")}>
          <div className="card-icon">
            <EyeIcon size={26} />
          </div>
          <div className="card-body">
            <h3>查看迁移包</h3>
            <p>只读查看包内清单与内容，不改动系统任何配置。</p>
          </div>
          <ArrowIcon size={20} className="card-arrow" />
        </button>
      </section>

      <section className="feature-row">
        <div className="feature">
          <h4>四类内容</h4>
          <p>AI 工具配置 · 系统环境变量 · 开发工具配置 · 自定义目录</p>
        </div>
        <div className="feature">
          <h4>安全优先</h4>
          <p>Argon2id + ChaCha20-Poly1305 口令加密，密钥正则扫描告警</p>
        </div>
        <div className="feature">
          <h4>可回滚</h4>
          <p>还原前自动备份被覆盖的原文件，随时恢复</p>
        </div>
      </section>
    </div>
  );
}
