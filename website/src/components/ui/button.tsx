import { Button } from '@ui-sdk/react/button';
import type { ComponentProps, ReactNode } from 'react';

type Props = Omit<ComponentProps<typeof Button>, 'children' | 'className' | 'render'> & {
  children: ReactNode;
  icon?: ReactNode;
  size?: 'sm' | 'md' | 'lg';
  variant?: 'outline' | 'solid';
  className?: string;
};

export function UiButton({
  children, icon, size = 'md', variant = 'outline', className = '', type = 'button', ...props
}: Props) {
  return (
    <Button {...props} type={type} data-size={size} data-variant={variant} className={`ui-button ${className}`}>
      {icon}
      {children}
    </Button>
  );
}
