import type { ReactNode } from 'react';
import { Loader2 } from 'lucide-react';

interface GlassButtonProps {
  children: ReactNode;
  onClick?: () => void;
  type?: 'button' | 'submit' | 'reset';
  disabled?: boolean;
  loading?: boolean;
  variant?: 'primary' | 'secondary' | 'danger' | 'ghost';
  className?: string;
}

const variantClasses = {
  primary: 'bg-gradient-to-r from-primary to-secondary hover:from-primary-light hover:to-secondary text-white',
  secondary: 'glass',
  danger: 'bg-red-500/20 border-red-500/30 hover:bg-red-500/30 text-red-400',
  ghost: 'bg-transparent border-transparent hover:bg-white/10',
};

export default function GlassButton({
  children,
  onClick,
  type = 'button',
  disabled = false,
  loading = false,
  variant = 'secondary',
  className = '',
}: GlassButtonProps) {
  return (
    <button
      type={type}
      onClick={onClick}
      disabled={disabled || loading}
      className={`
        glass-button inline-flex items-center justify-center gap-2
        disabled:opacity-50 disabled:cursor-not-allowed disabled:hover:scale-100
        ${variantClasses[variant]}
        ${className}
      `}
    >
      {loading && <Loader2 className="w-4 h-4 animate-spin" />}
      {children}
    </button>
  );
}
