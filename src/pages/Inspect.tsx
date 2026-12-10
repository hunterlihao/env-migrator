import { useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { EyeIcon } from "../components/icons";
import { inspectBundle } from "../lib/api";
import type { InspectResult } from "../lib/types";
import { CATEGORY_LABEL } from "../lib/types";

export default function Inspect() {
  const [path, setPath] = useState("");
  const [passphrase, setPassphrase] = useState("");
  const [result, setResult] = useState<InspectResult | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  async function chooseFile() {
    const p = await open({
      multiple: false,
      filters: [{ name: "Env Migrator 迁移包", extensions: ["envmig"] }],
    });
    if (typeof p === "string") setPath(p);
  }

  async function parse() {
    setError(null);
    if (!path) {
      setError("请选择迁移包");
      return;
    }
    setBusy(true);
    try {
      const r = await inspectBundle(path, passphrase);
      setResult(r);
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  }

  return (
    <div className="page">
      <div className="page-head">
        <h2>查看迁移包</h2>
        <p>只读查看包内清单，不会改动系统任何配置。</p>
      </div>

      {error && <div className="banner error">{error}</div>}

      <section className="form-block">
        <label className="field">
          <span>迁移包文件</span>
          <div className="field-row">
            <input value={path} placeholder="选择 .envmig 文件" onChange={(e) => setPath(e.target.value)} />
            <button className="btn" onClick={chooseFile}>
              选择…
            </button>
          </div>
        </label>
        <label className="field">
          <span>解密口令（未加密包留空）</span>
          <input
            type="password"
            value={passphrase}
            placeholder="输入迁移包口令"
            onChange={(e) => setPassphrase(e.target.value)}
          />
        </label>
        <div>
          <button className="btn primary" onClick={parse} disabled={busy}>
            {busy ? "解析中…" : "解析查看"}
          </button>
        </div>
      </section>

      {result && (
        <>
          <div className="meta-bar">
            <span>创建于 {result.manifest.createdAt}</span>
            <span>来源机器 {result.manifest.sourceHost}</span>
            <span>{result.manifest.encrypted ? "已加密" : "未加密"}</span>
            <span>共 {result.manifest.items.length} 项</span>
          </div>

          <div className="scroll-area">
            <table className="table">
              <thead>
                <tr>
                  <th className="col-cat">类别</th>
                  <th>内容</th>
                  <th className="col-act">类型</th>
                </tr>
              </thead>
              <tbody>
                {result.preview.map((p) => (
                  <tr key={p.id} className={p.sensitive ? "sensitive" : ""}>
                    <td className="col-cat">{CATEGORY_LABEL[p.category]}</td>
                    <td>
                      <span className="mono">{p.target}</span>
                      {p.sensitive && <span className="badge badge-warn">敏感</span>}
                    </td>
                    <td className="col-act">
                      {p.kind === "envvar" ? (
                        <span className="badge badge-info">环境变量</span>
                      ) : (
                        <span className="badge badge-muted">文件</span>
                      )}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </>
      )}

      {!result && (
        <div className="empty">
          <EyeIcon size={40} />
          <p>选择迁移包后点击「解析查看」</p>
        </div>
      )}
    </div>
  );
}
