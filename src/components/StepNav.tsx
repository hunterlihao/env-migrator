interface Props {
  steps: string[];
  current: number;
}

export default function StepNav({ steps, current }: Props) {
  return (
    <div className="steps">
      {steps.map((label, i) => {
        const n = i + 1;
        const state = n < current ? "done" : n === current ? "active" : "";
        return (
          <div key={label} className={`step ${state}`}>
            <span className="step-dot">{n}</span>
            <span className="step-label">{label}</span>
          </div>
        );
      })}
    </div>
  );
}
