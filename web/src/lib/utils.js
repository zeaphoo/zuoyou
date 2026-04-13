import { clsx } from "clsx";
import { twMerge } from "tailwind-merge";

export function cn(...inputs) {
  return twMerge(clsx(inputs));
}

// Re-export formatters from utils
export {
  formatPercent,
  formatNumber,
  formatPrice,
  formatPriceCurrency,
  formatDecimal,
  timestampms,
  humanizeDurationFromSeconds,
  setTimezone,
  getTimezone,
} from '../utils/formatters';

// Helper functions for components
export function formatCurrency(value, currency = 'USDT', decimals = 2) {
  if (value === null || value === undefined) return 'N/A';
  return `${value.toFixed(decimals)} ${currency}`;
}

export function formatDate(timestamp) {
  if (!timestamp) return 'N/A';
  return new Date(timestamp).toLocaleString();
}
