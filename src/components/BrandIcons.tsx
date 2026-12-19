import React from "react";
import apacheSvg from "../assets/brands/apache.svg";
import nginxSvg from "../assets/brands/nginx.svg";
import phpSvg from "../assets/brands/php.svg";
import mariadbSvg from "../assets/brands/mariadb.svg";
import mysqlSvg from "../assets/brands/mysql.svg";
import postgresqlSvg from "../assets/brands/postgresql.svg";
import mongodbSvg from "../assets/brands/mongodb.svg";
import redisSvg from "../assets/brands/redis.svg";
import memcachedSvg from "../assets/brands/memcached.svg";
import mailpitSvg from "../assets/brands/mailpit.svg";
import phpmyadminSvg from "../assets/brands/phpmyadmin.svg";
import nodejsSvg from "../assets/brands/nodejs.svg";
import pythonSvg from "../assets/brands/python.svg";
import cloudflareSvg from "../assets/brands/cloudflare.svg";

interface BrandIconProps {
  id: string;
  engine?: string | null;
  className?: string;
}

const ICON_MAP: Record<string, { src: string; alt: string; tileBg: string; imgClass?: string }> = {
  apache: { src: apacheSvg, alt: "Apache", tileBg: "rgba(210, 33, 40, 0.12)" },
  nginx: { src: nginxSvg, alt: "Nginx", tileBg: "rgba(0, 150, 57, 0.14)" },
  php: { src: phpSvg, alt: "PHP", tileBg: "rgba(119, 123, 180, 0.16)" },
  mariadb: {
    src: mariadbSvg,
    alt: "MariaDB",
    tileBg: "rgba(224, 242, 254, 0.9)",
  },
  mysql_oracle: {
    src: mysqlSvg,
    alt: "MySQL",
    tileBg: "rgba(0, 117, 143, 0.14)",
  },
  postgresql: { src: postgresqlSvg, alt: "PostgreSQL", tileBg: "rgba(51, 103, 145, 0.16)" },
  mongodb: { src: mongodbSvg, alt: "MongoDB", tileBg: "rgba(71, 162, 72, 0.14)" },
  redis: { src: redisSvg, alt: "Redis", tileBg: "rgba(220, 56, 45, 0.14)" },
  memcached: { src: memcachedSvg, alt: "Memcached", tileBg: "rgba(6, 182, 212, 0.14)" },
  mailpit: { src: mailpitSvg, alt: "Mailpit", tileBg: "rgba(15, 23, 42, 0.82)" },
  phpmyadmin: { src: phpmyadminSvg, alt: "phpMyAdmin", tileBg: "rgba(248, 156, 14, 0.14)" },
  nodejs: { src: nodejsSvg, alt: "Node.js", tileBg: "rgba(95, 160, 78, 0.14)" },
  python: { src: pythonSvg, alt: "Python", tileBg: "rgba(55, 118, 171, 0.16)" },
  tunnel: { src: cloudflareSvg, alt: "Cloudflare Tunnel", tileBg: "rgba(243, 128, 32, 0.14)" },
  cloudflared: { src: cloudflareSvg, alt: "Cloudflare Tunnel", tileBg: "rgba(243, 128, 32, 0.14)" },
};

/**
 * Renders the authentic original brand SVG artwork (from Devicon, Simple Icons & Mailpit official assets)
 * inside a consistent rounded icon tile that stays legible across all dark and light themes.
 */
export const BrandIcon: React.FC<BrandIconProps> = ({
  id,
  engine,
  className = "h-5 w-5 shrink-0",
}) => {
  const normalized = id.toLowerCase();
  const key =
    normalized === "mysql"
      ? engine?.toLowerCase() === "mysql"
        ? "mysql_oracle"
        : "mariadb"
      : normalized;

  const meta = ICON_MAP[key];
  if (!meta) {
    return (
      <span
        className={`inline-flex items-center justify-center rounded-lg bg-blue-500/15 font-mono text-[10px] font-bold text-blue-400 ${className}`}
      >
        {id.slice(0, 2).toUpperCase()}
      </span>
    );
  }

  return (
    <span
      className={`inline-flex items-center justify-center overflow-hidden rounded-lg p-[14%] ${className}`}
      style={{ backgroundColor: meta.tileBg }}
    >
      <img
        src={meta.src}
        alt={meta.alt}
        draggable={false}
        className={`h-full w-full object-contain ${meta.imgClass ?? ""}`}
      />
    </span>
  );
};
