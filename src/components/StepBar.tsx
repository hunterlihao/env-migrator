interface Props {
  steps: string[];
  current: number;
}

export default function StepBar({ steps, current }: Props) {
  return (
    <div className="stepbar">
      {steps.map((label, i) => {
        const idx = i + 1;
        const state = idx < current ? "done" : idx === current ? "active" : "todo";
        return (
          <div key={label} className={`stepbar-item ${state}`}>
            <span className="stepbar-dot">{idx < current ? "✓" : idx}</span>
            <span className="stepbar-label">{label}</span>
            {i < steps.length - 1 && <span className="stepbar-line" />}
          </div>
        );
      })}
    </div>
  );
}
