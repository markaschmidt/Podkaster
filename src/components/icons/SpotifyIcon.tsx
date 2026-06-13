interface SpotifyIconProps {
  className?: string;
  title?: string;
}

export function SpotifyIcon({ className, title = "Spotify" }: SpotifyIconProps) {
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
        d="M12 0C5.4 0 0 5.4 0 12s5.4 12 12 12 12-5.4 12-12S18.66 0 12 0zm5.52 17.35c-.2.32-.62.42-.94.22-2.55-1.56-5.77-1.91-9.56-1.05-.37.08-.74-.15-.82-.52-.08-.37.15-.74.52-.82 4.17-.95 7.74-.55 10.6 1.22.32.2.42.62.2.95zm1.48-3.3c-.25.41-.78.54-1.19.29-2.92-1.79-7.38-2.31-10.83-1.26-.47.14-.97-.12-1.11-.59-.14-.47.12-.97.59-1.11 3.92-1.19 8.9-.61 12.23 1.45.41.25.54.78.31 1.21zm.13-3.44C15.24 8.4 8.82 8.16 5.16 9.28c-.57.17-1.17-.15-1.34-.72-.17-.57.15-1.17.72-1.34 4.2-1.27 11.31-1.02 15.72 1.5.51.31.67.98.36 1.49-.31.51-.98.67-1.49.36z"
      />
    </svg>
  );
}
