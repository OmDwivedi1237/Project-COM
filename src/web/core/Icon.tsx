/** The outlines of `docs/design`, on a grid of 18 by 18. */
const ICONS = {
  alert: <path d="M9 2.5 16 15H2zM9 7v3.5M9 12.8v.01" />,
  courses: (
    <>
      <rect x="2.5" y="3" width="4.5" height="4.5" rx="1.2" />
      <rect x="2.5" y="10.5" width="4.5" height="4.5" rx="1.2" />
      <path d="M10 5.2h5.5M10 12.8h5.5" />
    </>
  ),
  settings: (
    <>
      <path d="M2.5 5.5h7M13.5 5.5h2M2.5 12.5h2M8.5 12.5h7" />
      <circle cx="11.5" cy="5.5" r="2" />
      <circle cx="6.5" cy="12.5" r="2" />
    </>
  ),
  sync: <path d="M15 7a6.3 6.3 0 0 0-11.5-1M3 11a6.3 6.3 0 0 0 11.5 1M3.2 2.8V6h3.2M14.8 15.2V12h-3.2" />,
};

export function Icon({ name }: { name: keyof typeof ICONS }) {
  return (
    <svg className="icon" viewBox="0 0 18 18" aria-hidden="true">
      {ICONS[name]}
    </svg>
  );
}
