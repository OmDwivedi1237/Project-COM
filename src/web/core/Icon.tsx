/** The outlines of `docs/design`, on a grid of 18 by 18. */
const ICONS = {
  alert: <path d="M9 2.5 16 15H2zM9 7v3.5M9 12.8v.01" />,
  settings: (
    <>
      <path d="M2.5 5.5h7M13.5 5.5h2M2.5 12.5h2M8.5 12.5h7" />
      <circle cx="11.5" cy="5.5" r="2" />
      <circle cx="6.5" cy="12.5" r="2" />
    </>
  ),
};

export function Icon({ name }: { name: keyof typeof ICONS }) {
  return (
    <svg className="icon" viewBox="0 0 18 18" aria-hidden="true">
      {ICONS[name]}
    </svg>
  );
}
