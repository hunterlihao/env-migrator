import { useEffect, useMemo, useState } from "react";
import { open, save } from "@tauri-apps/plugin-dialog";
import { revealItemInDir } from "@tauri-apps/plugin-opener";
import StepBar from "../components/StepBar";
import { CheckIcon, FolderIcon, WarnIcon } from "../components/icons";
import { createBundle, defaultOutputPath, listCatalog, scanSensitive } from "../lib/api";
import type { BundleInfo, CatalogItem, Category, SensitiveHit } from "../lib/types";
import { CATEGORY_LABEL } from "../lib/types";

const STEPS = ["选择内容", "安全与确认", "完成"];

function formatSize(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / 1024 / 1024).toFixed(2)} MB`;
}

export default function Backup() {
  const [catalog, setCatalog] = useState<CatalogItem[]>([]);
  const [selected, setSelected] = useState<Set<string>>(new Set());
  const [customDirs, setCustomDirs] = useState<string[]>([]);
  const [step, setStep] = useState(1);
  const [hits, setHits] = useState<SensitiveHit[]>([]);
  const [passphrase, setPassphrase] = useState("");
  const [confirmPass, setConfirmPass] = useState("");
  const [outputPath, setOutputPath] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [result, setResult] = useState<BundleInfo | null>(null);

  useEffect(() => {
    listCatalog()
      .then((items) => {
        setCatalog(items);
        setSelected(new Set(items.filter((i) => i.defaultSelected && i.exists).map((i) => i.id)));
      })
      .catch((e) => setError(String(e)));
    defaultOutputPath().then(setOutputPath).catch(() => undefined);
  }, []);

  const groups = useMemo(() => {
    const order: Category[] = ["ai", "env", "dev"];
    const map = new Map<Category, CatalogItem[]>();
    for (const item of catalog) {
      if (!map.has(item.category)) map.set(item.category, []);
      map.get(item.category)!.push(item);
    }
    return order.filter((c) => map.has(c)).map((c) => [c, map.get(c)!] as [Category, CatalogItem[]]);
  }, [catalog]);

  function toggle(id: string) {
    setSelected((prev) => {
      const next = new Set(prev);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });
  }

  function toggleGroup(items: CatalogItem[], on: boolean) {
    setSelected((prev) => {
      const next = new Set(prev);
      for (const it of items) {
        if (!it.exists) continue;
        if (on) next.add(it.id);
        else next.delete(it.id);
      }
      return next;
    });
  }

  async function addDirs() {
    const res = await open({ directory: true, multiple: true });
    if (!res) return;
    const arr = Array.isArray(res) ? res : [res];
    setCustomDirs((prev) => Array.from(new Set([...prev, ...arr])));
  }

  function removeDir(dir: string) {
    setCustomDirs((prev) => prev.filter((d) => d !== dir));
  }

  async function chooseOutput() {
    const p = await save({
      defaultPath: "env-migration.envmig",
      filters: [{ name: "Env Migrator 迁移包", extensions: ["envmig"] }],
    });
    if (p) setOutputPath(p);
  }

  async function goStep2() {
    setError(null);
    setBusy(true);
    try {
      const h = await scanSensitive(Array.from(selected), customDirs);
      setHits(h);
      setStep(2);
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  }

  async function doBackup() {
    setError(null);
    if (!outputPath.trim()) {
      setError("请选择迁移包保存位置");
      return;
    }
    if (passphrase !== confirmPass) {
      setError("两次输入的口令不一致");
      return;
    }
    setBusy(true);
    try {
      const info = await createBundle({
        selectedIds: Array.from(selected),
        customDirs,
        passphrase,
        outputPath,
      });
      setResult(info);
      setStep(3);
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  }

  function reset() {
    setStep(1);
    setResult(null);
    setHits([]);
    setPassphrase("");
    setConfirmPass("");
    setError(null);
    defaultOutputPath().then(setOutputPath).catch(() => undefined);
  }

  const totalSelected = selected.size + customDirs.length;

  return (
    <div className="page">
      <div className="page-head">
        <h2>备份迁移包</h2>
        <p>勾选要迁移的内容，加密打包为一个便携文件。</p>
      </div>
      <StepBar steps={STEPS} current={step} />

      {error && <div className="banner error">{error}</div>}

      {step === 1 && (
        <>
          <div className="scroll-area">
            {groups.map(([cat, items]) => (
              <section className="group" key={cat}>
                <div className="group-head">
                  <h3>{CATEGORY_LABEL[cat]}</h3>
                  <div className="group-tools">
                    <button className="link" onClick={() => toggleGroup(items, true)}>
                      全选
                    </button>
                    <button className="link" onClick={() => toggleGroup(items, false)}>
                      清空
                    </button>
                  </div>
                </div>
                <div className="group-items">
                  {items.map((item) => (
                    <label
                      key={item.id}
                      className={`item ${!item.exists ? "missing" : ""} ${item.sensitive ? "sensitive" : ""}`}
                    >
                      <input
                        type="checkbox"
                        checked={selected.has(item.id)}
                        disabled={!item.exists}
                        onChange={() => toggle(item.id)}
                      />
                      <div className="item-main">
                        <div className="item-title">
                          <span>{item.label}</span>
                          {item.sensitive && <span className="badge badge-warn">敏感</span>}
                          {item.kind === "envvar" && <span className="badge badge-info">环境变量</span>}
                          {!item.exists && <span className="badge badge-muted">未检测到</span>}
                        </div>
                        <div className="item-desc">{item.description}</div>
                        <div className="item-path">{item.resolved}</div>
                      </div>
                    </label>
                  ))}
                </div>
              </section>
            ))}

            <section className="group">
              <div className="group-head">
                <h3>{CATEGORY_LABEL.custom}</h3>
                <div className="group-tools">
                  <button className="link" onClick={addDirs}>
                    添加目录
                  </button>
                </div>
              </div>
              {customDirs.length === 0 ? (
                <p className="muted pad">未添加自定义目录（可选）</p>
              ) : (
                <ul className="dir-list">
                  {customDirs.map((d) => (
                    <li key={d}>
                      <FolderIcon size={16} />
                      <span className="dir-path">{d}</span>
                      <button className="link danger" onClick={() => removeDir(d)}>
                        移除
                      </button>
                    </li>
                  ))}
                </ul>
              )}
            </section>
          </div>

          <div className="page-foot">
            <span className="muted">已选择 {totalSelected} 项</span>
            <button className="btn primary" disabled={totalSelected === 0 || busy} onClick={goStep2}>
              {busy ? "扫描中…" : "下一步"}
            </button>
          </div>
        </>
      )}

      {step === 2 && (
        <>
          <div className="scroll-area">
            {hits.length === 0 ? (
              <div className="notice ok">
                <CheckIcon size={20} />
                <span>未发现明显敏感凭据。仍建议设置口令加密以防万一。</span>
              </div>
            ) : (
              <div className="notice warn">
                <WarnIcon size={20} />
                <div>
                  <strong>检测到 {hits.length} 处疑似敏感信息</strong>
                  <ul className="hit-list">
                    {hits.map((h, i) => (
                      <li key={i}>
                        <code>{h.itemId}</code> · {h.pattern} · <code>{h.sample}</code>
                      </li>
                    ))}
                  </ul>
                  <p className="muted">强烈建议设置口令加密后再打包。</p>
                </div>
              </div>
            )}

            <section className="form-block">
              <label className="field">
                <span>加密口令（留空则不加密）</span>
                <input
                  type="password"
                  value={passphrase}
                  placeholder="设置一个迁移包口令"
                  onChange={(e) => setPassphrase(e.target.value)}
                />
              </label>
              <label className="field">
                <span>确认口令</span>
                <input
                  type="password"
                  value={confirmPass}
                  placeholder="再次输入口令"
                  onChange={(e) => setConfirmPass(e.target.value)}
                />
              </label>
              <label className="field">
                <span>保存位置</span>
                <div className="field-row">
                  <input
                    value={outputPath}
                    placeholder="选择 .envmig 保存路径"
                    onChange={(e) => setOutputPath(e.target.value)}
                  />
                  <button className="btn" onClick={chooseOutput}>
                    选择…
                  </button>
                </div>
              </label>
            </section>
          </div>

          <div className="page-foot">
            <button className="btn" onClick={() => setStep(1)} disabled={busy}>
              上一步
            </button>
            <button className="btn primary" onClick={doBackup} disabled={busy}>
              {busy ? "打包中…" : "开始备份"}
            </button>
          </div>
        </>
      )}

      {step === 3 && result && (
        <div className="result">
          <div className="result-icon ok">
            <CheckIcon size={30} />
          </div>
          <h2>备份完成</h2>
          <div className="kv">
            <div>
              <span>文件</span>
              <code>{result.path}</code>
            </div>
            <div>
              <span>大小</span>
              <span>{formatSize(result.size)}</span>
            </div>
            <div>
              <span>条目</span>
              <span>{result.itemCount} 项</span>
            </div>
            <div>
              <span>加密</span>
              <span>{result.encrypted ? "已加密" : "未加密"}</span>
            </div>
            <div>
              <span>SHA256</span>
              <code className="hash">{result.sha256}</code>
            </div>
          </div>
          <div className="actions">
            <button className="btn" onClick={() => revealItemInDir(result.path).catch(() => undefined)}>
              打开所在文件夹
            </button>
            <button className="btn primary" onClick={reset}>
              再备份一个
            </button>
          </div>
        </div>
      )}
    </div>
  );
}
