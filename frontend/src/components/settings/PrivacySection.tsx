import { useTranslation } from "react-i18next";
import PrivacyRoutes from "./PrivacyRoutes";

export default function PrivacySection() {
  const { t } = useTranslation();
  return (
    <div className="space-y-5 text-[13px]">
      <p className="leading-relaxed text-[var(--color-muted)]">{t("privacy.localPolicy")}</p>
      <PrivacyRoutes />
    </div>
  );
}
