import { useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { revealItemInDir } from "@tauri-apps/plugin-opener";
import StepBar from "../components/StepBar";
import { CheckIcon, WarnIcon } from "../components/icons";
import { inspectBundle, restoreBundle } from "../lib/api";
import type { InspectResult, PreviewItem, RestoreReport } from "../lib/types";
import { CATEGORY_LABEL } from "../lib/types";

const STEPS = ["选择迁移包", "差异预览", "完成"];

function actionBadge(p: PreviewItem) {
  if (p.action === "env") return <span className="badge badge-info">环境变量</span>;
  if (p.action === "overwrite") return <span className="badge badge-warn">覆盖</span>;
  return <span className="badge badge-ok">新增</span>;
}

export default function Restore() {
  const [path, setPath] = useState("");
  const [passphrase, setPassphrase] = useState("");
  const [inspect, setInspect] = useState<InspectResult | null>(null);
  const [selected, setSelected] = useState<Set<string>>(new Set());
  const [step, setStep] = useState(1);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [report, setReport] = useState<RestoreReport | null>(null);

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
      setInspect(r);
      setSelected(new Set(r.preview.map((p) => p.id)));
      setStep(2);
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  }

  function toggle(id: string) {
    setSelected((prev) => {
      const next = new Set(prev);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });
  }

  function toggleAll(on: boolean) {
    if (!inspect) return;
    setSelected(on ? new Set(inspect.preview.map((p) => p.id)) : new Set());
  }

  async function doRestore() {
    setError(null);
    setBusy(true);
    try {
      const r = await restoreBundle({
        path,
        passphrase,
        selectedIds: Array.from(selected),
      });
      setReport(r);
      setStep(3);
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  }

  function reset() {
    setStep(1);
    setInspect(null);
    setReport(null);
    setPath("");
    setPassphrase("");
    setError(null);
  }

  return (
    <div className="page">
      <div className="page-head">
        <h2>还原迁移包</h2>
        <p>解密迁移包，预览差异后选择要还原的项目。</p>
      </div>
      <StepBar steps={STEPS} current={step} />

      {error && <div className="banner error">{error}</div>}

      {step === 1 && (
        <>
          <div className="scroll-area">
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
            </section>
          </div>
          <div className="page-foot">
            <span />
            <button className="btn primary" onClick={parse} disabled={busy}>
              {busy ? "解析中…" : "解析迁移包"}
            </button>
          </div>
        </>
      )}

      {step === 2 && inspect && (
        <>
          <div className="meta-bar">
            <span>创建于 {inspect.manifest.createdAt}</span>
            <span>来源机器 {inspect.manifest.sourceHost}</span>
            <span>{inspect.manifest.encrypted ? "已加密" : "未加密"}</span>
            <span>共 {inspect.manifest.items.length} 项</span>
          </div>

          <div className="table-tools">
            <span className="muted">已选择 {selected.size} 项</span>
            <div className="group-tools">
              <button className="link" onClick={() => toggleAll(true)}>
                全选
              </button>
              <button className="link" onClick={() => toggleAll(false)}>
                清空
              </button>
            </div>
          </div>

          <div className="scroll-area">
            <table className="table">
              <thead>
                <tr>
                  <th className="col-check" />
                  <th className="col-cat">类别</th>
                  <th>目标</th>
                  <th className="col-act">操作</th>
                </tr>
              </thead>
              <tbody>
                {inspect.preview.map((p) => (
                  <tr key={p.id} className={p.sensitive ? "sensitive" : ""}>
                    <td className="col-check">
                      <input type="checkbox" checked={selected.has(p.id)} onChange={() => toggle(p.id)} />
                    </td>
                    <td className="col-cat">{CATEGORY_LABEL[p.category]}</td>
                    <td>
                      <span className="mono">{p.target}</span>
                      {p.sensitive && <span className="badge badge-warn">敏感</span>}
                    </td>
                    <td className="col-act">{actionBadge(p)}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>

          <div className="page-foot">
            <button className="btn" onClick={() => setStep(1)} disabled={busy}>
              上一步
            </button>
            <button className="btn primary" onClick={doRestore} disabled={busy || selected.size === 0}>
              {busy ? "还原中…" : "开始还原"}
            </button>
          </div>
        </>
      )}

      {step === 3 && report && (
        <div className="result">
          <div className="result-icon ok">
            <CheckIcon size={30} />
          </div>
          <h2>还原完成</h2>
          <div className="stat-row">
            <div className="stat">
              <strong>{report.restored.length}</strong>
              <span>成功</span>
            </div>
            <div className="stat">
              <strong>{report.skipped.length}</strong>
              <span>跳过</span>
            </div>
            <div className="stat">
              <strong>{report.failed.length}</strong>
              <span>失败</span>
            </div>
          </div>

          {report.failed.length > 0 && (
            <div className="notice warn">
              <WarnIcon size={20} />
              <div>
                <strong>部分项目还原失败</strong>
                <ul className="hit-list">
                  {report.failed.map((f, i) => (
                    <li key={i}>
                      <code>{f.item}</code> · {f.reason}
                    </li>
                  ))}
                </ul>
              </div>
            </div>
          )}

          {report.backupDir && (
            <div className="backup-note">
              <span>原文件已备份至：</span>
              <code>{report.backupDir}</code>
              <button className="btn small" onClick={() => revealItemInDir(report.backupDir!).catch(() => undefined)}>
                打开备份目录
              </button>
            </div>
          )}

          <div className="actions">
            <button className="btn primary" onClick={reset}>
              再还原一个
            </button>
          </div>
        </div>
      )}
    </div>
  );
}
