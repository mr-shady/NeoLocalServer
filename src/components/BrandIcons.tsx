import React from "react";

interface BrandIconProps {
  id: string;
  engine?: string | null;
  className?: string;
}

/**
 * Crisp vector brand marks for every service and runtime supported by NeoLocalServer.
 */
export const BrandIcon: React.FC<BrandIconProps> = ({
  id,
  engine,
  className = "h-5 w-5 shrink-0",
}) => {
  const key = (id === "mysql" && engine?.toLowerCase() === "mysql" ? "mysql_oracle" : id).toLowerCase();

  switch (key) {
    case "apache":
      return (
        <svg viewBox="0 0 32 32" className={className} fill="none" aria-hidden="true">
          <rect width="32" height="32" rx="8" fill="#D22128" fillOpacity="0.14" />
          <path
            d="M23.5 6.5C19.2 7.2 14.7 11.4 12.2 16.5C10.8 19.3 10.1 21.8 9.6 24.4L8.5 26.2L10.3 25.7C11.1 23.6 12.2 21.8 13.7 20.4C16.2 19.8 18.7 18.2 20.4 15.7C19.2 15.9 18 15.8 16.9 15.4C19.7 14.3 22.1 11.8 23.2 8.7L23.5 6.5Z"
            fill="url(#apache_feather)"
          />
          <path d="M9.6 24.8L21.2 9.2" stroke="#FEF08A" strokeWidth="1.2" strokeLinecap="round" strokeOpacity="0.85" />
          <defs>
            <linearGradient id="apache_feather" x1="23" y1="6.5" x2="9" y2="25.5" gradientUnits="userSpaceOnUse">
              <stop stopColor="#F59E0B" />
              <stop offset="0.45" stopColor="#EF4444" />
              <stop offset="1" stopColor="#9333EA" />
            </linearGradient>
          </defs>
        </svg>
      );

    case "nginx":
      return (
        <svg viewBox="0 0 32 32" className={className} fill="none" aria-hidden="true">
          <rect width="32" height="32" rx="8" fill="#009639" fillOpacity="0.16" />
          <path
            d="M16 5.2L25.4 10.6V21.4L16 26.8L6.6 21.4V10.6L16 5.2Z"
            fill="#009639"
          />
          <path
            d="M12.2 20.6V11.4H13.9L18.4 17.7V11.4H20.1V20.6H18.4L13.9 14.3V20.6H12.2Z"
            fill="#FFFFFF"
          />
        </svg>
      );

    case "php":
      return (
        <svg viewBox="0 0 32 32" className={className} fill="none" aria-hidden="true">
          <rect width="32" height="32" rx="8" fill="#777BB4" fillOpacity="0.16" />
          <ellipse cx="16" cy="16" rx="12.5" ry="7.8" fill="#777BB4" stroke="#A5B4FC" strokeWidth="1.1" />
          <text
            x="16"
            y="18.8"
            textAnchor="middle"
            fill="#FFFFFF"
            fontSize="8.6"
            fontWeight="800"
            fontFamily="ui-sans-serif, system-ui, sans-serif"
            fontStyle="italic"
          >
            php
          </text>
        </svg>
      );

    case "mysql":
    case "mariadb":
      return (
        <svg viewBox="0 0 32 32" className={className} fill="none" aria-hidden="true">
          <rect width="32" height="32" rx="8" fill="#0EA5E9" fillOpacity="0.14" />
          <path
            d="M6.5 21.5C8.5 18.2 11.2 14.8 14.5 13.6C16.8 12.8 18.6 10.6 19.6 8.8C20.3 7.6 21.8 7.5 22.8 8.3C23.8 9.1 24.4 10.6 25.5 11.3C24.2 12.1 22.8 12.2 21.7 13C20.2 14.2 19.5 16.5 21.4 18.8C22.4 20 24 20.6 25.5 21.5C22.8 22.3 19.8 21.9 17.7 20.2C16.2 19 14.5 19.1 12.6 20.4C10.8 21.6 8.5 22.1 6.5 21.5Z"
            fill="#0284C7"
          />
          <circle cx="21.4" cy="10.2" r="1.1" fill="#FDE68A" />
          <path d="M7.5 23.6H24.5" stroke="#C0765A" strokeWidth="2.1" strokeLinecap="round" />
        </svg>
      );

    case "mysql_oracle":
      return (
        <svg viewBox="0 0 32 32" className={className} fill="none" aria-hidden="true">
          <rect width="32" height="32" rx="8" fill="#00758F" fillOpacity="0.16" />
          <path
            d="M8 21C10.2 15.5 13.5 10.5 18.2 9.5C21.2 8.8 23.5 10.7 24.2 13.2C22.2 12.2 20.4 12.5 19.2 13.8C17.8 15.3 18 18.2 21.5 20.8C18.5 21.5 15.5 20 14.2 17.8C12.7 19.2 10.8 20.6 8 21Z"
            fill="#00758F"
          />
          <path d="M9 23.8H23.5" stroke="#F29111" strokeWidth="2.2" strokeLinecap="round" />
        </svg>
      );

    case "postgresql":
      return (
        <svg viewBox="0 0 32 32" className={className} fill="none" aria-hidden="true">
          <rect width="32" height="32" rx="8" fill="#336791" fillOpacity="0.18" />
          <path
            d="M16 7.5C11.3 7.5 8 10.7 8 15.2C8 18.2 9.8 20.5 12.3 21.4V23.8C12.3 24.6 13 25.2 13.8 25.2C14.7 25.2 15.3 24.5 15.3 23.6V21.7C15.5 21.7 15.8 21.7 16 21.7C17.8 21.7 19.4 21.1 20.6 20.1C20.9 22 22 23.8 23.9 23.8C24.7 23.8 25.2 23.2 25.2 22.5C25.2 21.8 24.6 21.3 23.9 21.3C23.1 21.3 22.9 20.2 23 18.6C23.6 17.6 24 16.4 24 15.2C24 10.7 20.7 7.5 16 7.5Z"
            fill="#3B82F6"
            fillOpacity="0.9"
          />
          <circle cx="13.5" cy="14" r="1.3" fill="#FFFFFF" />
          <circle cx="18.5" cy="14" r="1.3" fill="#FFFFFF" />
          <path d="M10.5 11.2C8.8 12.4 8.5 15.5 10.2 17.5" stroke="#BFDBFE" strokeWidth="1.4" strokeLinecap="round" />
        </svg>
      );

    case "mongodb":
      return (
        <svg viewBox="0 0 32 32" className={className} fill="none" aria-hidden="true">
          <rect width="32" height="32" rx="8" fill="#47A248" fillOpacity="0.16" />
          <path
            d="M16 5.5C16 5.5 21.8 11.1 21.8 17.1C21.8 21.2 19.2 24.1 16.6 25.3L16 26.8L15.4 25.3C12.8 24.1 10.2 21.2 10.2 17.1C10.2 11.1 16 5.5 16 5.5Z"
            fill="#47A248"
          />
          <path d="M16 9V25.2" stroke="#D1FAE5" strokeWidth="1.4" strokeLinecap="round" />
        </svg>
      );

    case "redis":
      return (
        <svg viewBox="0 0 32 32" className={className} fill="none" aria-hidden="true">
          <rect width="32" height="32" rx="8" fill="#DC382D" fillOpacity="0.16" />
          <ellipse cx="16" cy="21.2" rx="9" ry="3.4" fill="#991B1B" />
          <ellipse cx="16" cy="17.4" rx="9" ry="3.4" fill="#DC2626" />
          <ellipse cx="16" cy="13.6" rx="9" ry="3.4" fill="#EF4444" />
          <circle cx="12.4" cy="13.2" r="1.3" fill="#FFFFFF" />
          <rect x="15.4" y="12.2" width="2.4" height="2.2" rx="0.4" fill="#FFFFFF" />
          <path d="M20 12.2L21.3 14.3H18.7L20 12.2Z" fill="#FFFFFF" />
        </svg>
      );

    case "memcached":
      return (
        <svg viewBox="0 0 32 32" className={className} fill="none" aria-hidden="true">
          <rect width="32" height="32" rx="8" fill="#06B6D4" fillOpacity="0.16" />
          <rect x="7" y="8" width="18" height="16" rx="4" fill="#0891B2" />
          <path d="M17.2 10.8L12.5 16.8H16.2L14.8 21.2L19.5 15.2H15.8L17.2 10.8Z" fill="#ECFEFF" />
        </svg>
      );

    case "mailpit":
      return (
        <svg viewBox="0 0 32 32" className={className} fill="none" aria-hidden="true">
          <rect width="32" height="32" rx="8" fill="#14B8A6" fillOpacity="0.16" />
          <rect x="6.5" y="9" width="19" height="14" rx="3" fill="#0F766E" stroke="#2DD4BF" strokeWidth="1.2" />
          <path d="M7.5 10.5L16 17L24.5 10.5" stroke="#CCFBF1" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round" />
        </svg>
      );

    case "phpmyadmin":
      return (
        <svg viewBox="0 0 32 32" className={className} fill="none" aria-hidden="true">
          <rect width="32" height="32" rx="8" fill="#F59E0B" fillOpacity="0.16" />
          <path d="M9 22L15.5 7.5V22H9Z" fill="#6C78AF" />
          <path d="M16.8 11L23 22H16.8V11Z" fill="#F89C0E" />
          <path d="M7.5 24H24.5" stroke="#F89C0E" strokeWidth="2" strokeLinecap="round" />
        </svg>
      );

    case "nodejs":
      return (
        <svg viewBox="0 0 32 32" className={className} fill="none" aria-hidden="true">
          <rect width="32" height="32" rx="8" fill="#5FA04E" fillOpacity="0.16" />
          <path d="M16 5.5L25 10.7V21.3L16 26.5L7 21.3V10.7L16 5.5Z" fill="#5FA04E" />
          <text
            x="16"
            y="19"
            textAnchor="middle"
            fill="#FFFFFF"
            fontSize="8.8"
            fontWeight="800"
            fontFamily="ui-sans-serif, system-ui, sans-serif"
          >
            JS
          </text>
        </svg>
      );

    case "python":
      return (
        <svg viewBox="0 0 32 32" className={className} fill="none" aria-hidden="true">
          <rect width="32" height="32" rx="8" fill="#3776AB" fillOpacity="0.16" />
          <path
            d="M15.8 7C12.3 7 12.6 8.5 12.6 8.5V10.5H16.2V11.2H11.1C11.1 11.2 8.5 10.9 8.5 14.5C8.5 18.1 10.8 18 10.8 18H12.1V16.1C12.1 16.1 12 13.8 14.4 13.8H18.1C18.1 13.8 20.1 13.8 20.1 11.8V8.8C20.1 8.8 20.4 7 15.8 7Z"
            fill="#3776AB"
          />
          <circle cx="14.2" cy="9.1" r="0.9" fill="#FFFFFF" />
          <path
            d="M16.2 25C19.7 25 19.4 23.5 19.4 23.5V21.5H15.8V20.8H20.9C20.9 20.8 23.5 21.1 23.5 17.5C23.5 13.9 21.2 14 21.2 14H19.9V15.9C19.9 15.9 20 18.2 17.6 18.2H13.9C13.9 18.2 11.9 18.2 11.9 20.2V23.2C11.9 23.2 11.6 25 16.2 25Z"
            fill="#FFD43B"
          />
          <circle cx="17.8" cy="22.9" r="0.9" fill="#1E293B" />
        </svg>
      );

    case "tunnel":
    case "cloudflared":
      return (
        <svg viewBox="0 0 32 32" className={className} fill="none" aria-hidden="true">
          <rect width="32" height="32" rx="8" fill="#F38020" fillOpacity="0.16" />
          <path
            d="M10.5 22H22.2C24.3 22 25.8 20.5 25.8 18.6C25.8 16.9 24.6 15.6 23 15.3C22.4 12.1 19.6 9.8 16.2 9.8C13.2 9.8 10.6 11.8 9.8 14.5C7.7 14.8 6.2 16.5 6.2 18.5C6.2 20.5 8 22 10.5 22Z"
            fill="#F38020"
          />
          <path d="M13 18.5L16 15.5L19 18.5" stroke="#FFFFFF" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round" />
        </svg>
      );

    default:
      return (
        <svg viewBox="0 0 32 32" className={className} fill="none" aria-hidden="true">
          <rect width="32" height="32" rx="8" fill="#3B82F6" fillOpacity="0.16" />
          <rect x="8" y="9" width="16" height="5" rx="2" fill="#60A5FA" />
          <rect x="8" y="18" width="16" height="5" rx="2" fill="#3B82F6" />
        </svg>
      );
  }
};
