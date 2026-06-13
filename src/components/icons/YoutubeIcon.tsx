interface YoutubeIconProps {
  className?: string;
  title?: string;
}

export function YoutubeIcon({ className, title = "YouTube" }: YoutubeIconProps) {
  return (
    <svg
      className={className}
      viewBox="0 0 24 24"
      width="20"
      height="20"
      aria-hidden={title ? undefined : true}
      role={title ? "img" : "presentation"}
    >
      {title ? <title>{title}</title> : null}
      <path
        fill="currentColor"
        d="M23.5 6.2c-.3-1.1-1.2-2-2.3-2.3C19.3 3.5 12 3.5 12 3.5s-7.3 0-9.2.4C1.7 4.2.8 5.1.5 6.2.1 8.1.1 12 .1 12s0 3.9.4 5.8c.3 1.1 1.2 2 2.3 2.3 1.9.4 9.2.4 9.2.4s7.3 0 9.2-.4c1.1-.3 2-1.2 2.3-2.3.4-1.9.4-5.8.4-5.8s0-3.9-.4-5.8zM9.75 15.02V8.98L15.5 12l-5.75 3.02z"
      />
    </svg>
  );
}
