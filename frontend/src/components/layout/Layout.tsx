import type { ReactNode } from 'react';
import Navbar from './Navbar';

interface LayoutProps {
  children: ReactNode;
}

const bgDecorations = [
  {
    className: 'absolute top-20 left-10 w-72 h-72 bg-primary/20 rounded-full blur-3xl animate-float',
  },
  {
    className: 'absolute top-40 right-20 w-96 h-96 bg-secondary/20 rounded-full blur-3xl animate-float-delayed',
  },
  {
    className: 'absolute bottom-20 left-1/3 w-80 h-80 bg-accent/15 rounded-full blur-3xl animate-float',
  },
];

export default function Layout({ children }: LayoutProps) {
  return (
    <div className="min-h-screen relative overflow-hidden">
      {bgDecorations.map((deco, index) => (
        <div key={index} className={deco.className} />
      ))}
      
      <Navbar />
      
      <main className="pt-20 min-h-screen relative z-10">
        {children}
      </main>
    </div>
  );
}
