import type { ReactNode } from 'react';
import { useEffect } from 'react';
import { X } from 'lucide-react';
import GlassButton from './GlassButton';

interface ModalProps {
  isOpen: boolean;
  onClose: () => void;
  title?: string;
  children: ReactNode;
  size?: 'sm' | 'md' | 'lg' | 'xl';
}

const sizeClasses = {
  sm: 'max-w-sm',
  md: 'max-w-md',
  lg: 'max-w-lg',
  xl: 'max-w-2xl',
};

export default function Modal({ isOpen, onClose, title, children, size = 'md' }: ModalProps) {
  useEffect(() => {
    if (isOpen) {
      document.body.style.overflow = 'hidden';
    } else {
      document.body.style.overflow = '';
    }
    return () => {
      document.body.style.overflow = '';
    };
  }, [isOpen]);

  if (!isOpen) return null;

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center p-4">
      <div
        className="absolute inset-0 bg-black/60 backdrop-blur-sm"
        onClick={onClose}
      />
      
      <div
        className={`
          relative w-full ${sizeClasses[size]} glass-card animate-slide-up
          max-h-[90vh] overflow-y-auto
        `}
      >
        {title && (
          <div className="flex items-center justify-between mb-4 pb-4 border-b border-white/10">
            <h3 className="text-xl font-semibold">{title}</h3>
            <GlassButton
              variant="ghost"
              onClick={onClose}
              className="p-2 !px-0"
            >
              <X className="w-5 h-5" />
            </GlassButton>
          </div>
        )}
        
        {children}
      </div>
    </div>
  );
}
