import { useState, useEffect } from 'react';
import { Link, useNavigate } from 'react-router-dom';
import { Mail, Lock, User, Eye, EyeOff } from 'lucide-react';
import GlassCard from '@/components/ui/GlassCard';
import GlassButton from '@/components/ui/GlassButton';
import { GlassInput } from '@/components/ui/GlassInput';
import { useAuthStore } from '@/store/authStore';
import type { RegisterRequest } from '@/types';

export default function Register() {
  const navigate = useNavigate();
  const { register, isLoading, error, isAuthenticated, clearError } = useAuthStore();

  const [formData, setFormData] = useState<RegisterRequest & { confirmPassword: string }>({
    email: '',
    username: '',
    password: '',
    confirmPassword: '',
  });
  const [showPassword, setShowPassword] = useState(false);
  const [showConfirmPassword, setShowConfirmPassword] = useState(false);
  const [errors, setErrors] = useState<Record<string, string>>({});

  useEffect(() => {
    if (isAuthenticated) {
      navigate('/');
    }
    return () => clearError();
  }, [isAuthenticated, navigate, clearError]);

  const validateForm = () => {
    const newErrors: Record<string, string> = {};
    
    if (!formData.email) {
      newErrors.email = '请输入邮箱';
    } else if (!/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(formData.email)) {
      newErrors.email = '请输入有效的邮箱地址';
    }
    
    if (!formData.username) {
      newErrors.username = '请输入用户名';
    } else if (formData.username.length < 2) {
      newErrors.username = '用户名至少需要2个字符';
    }
    
    if (!formData.password) {
      newErrors.password = '请输入密码';
    } else if (formData.password.length < 6) {
      newErrors.password = '密码至少需要6个字符';
    }
    
    if (!formData.confirmPassword) {
      newErrors.confirmPassword = '请确认密码';
    } else if (formData.password !== formData.confirmPassword) {
      newErrors.confirmPassword = '两次密码输入不一致';
    }
    
    setErrors(newErrors);
    return Object.keys(newErrors).length === 0;
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    
    if (!validateForm()) return;
    
    const { confirmPassword, ...registerData } = formData;
    const success = await register(registerData);
    if (success) {
      navigate('/');
    }
  };

  const handleChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    const { name, value } = e.target;
    setFormData((prev) => ({ ...prev, [name]: value }));
    if (errors[name]) {
      setErrors((prev) => ({ ...prev, [name]: '' }));
    }
  };

  return (
    <div className="min-h-[calc(100vh-5rem)] flex items-center justify-center px-4 py-8">
      <div className="w-full max-w-md animate-slide-up">
        <div className="text-center mb-8">
          <div className="w-16 h-16 mx-auto mb-4 rounded-2xl bg-gradient-to-br from-primary to-secondary flex items-center justify-center animate-glow">
            <span className="text-white font-bold text-2xl">L</span>
          </div>
          <h1 className="text-3xl font-bold gradient-text mb-2">创建账户</h1>
          <p className="text-gray-400">加入 LetsDo，开始您的团队协作之旅</p>
        </div>

        <GlassCard className="p-8">
          {error && (
            <div className="mb-4 p-3 rounded-xl bg-red-500/10 border border-red-500/30 text-red-400 text-sm">
              {error}
            </div>
          )}

          <form onSubmit={handleSubmit} className="space-y-5">
            <div className="relative">
              <GlassInput
                label="用户名"
                type="text"
                name="username"
                placeholder="您的昵称"
                value={formData.username}
                onChange={handleChange}
                error={errors.username}
                className="pl-10"
              />
              <User className="absolute left-3 top-9 w-5 h-5 text-gray-400 pointer-events-none" />
            </div>

            <div className="relative">
              <GlassInput
                label="邮箱"
                type="email"
                name="email"
                placeholder="your@email.com"
                value={formData.email}
                onChange={handleChange}
                error={errors.email}
                className="pl-10"
              />
              <Mail className="absolute left-3 top-9 w-5 h-5 text-gray-400 pointer-events-none" />
            </div>

            <div className="relative">
              <GlassInput
                label="密码"
                type={showPassword ? 'text' : 'password'}
                name="password"
                placeholder="至少6个字符"
                value={formData.password}
                onChange={handleChange}
                error={errors.password}
                className="pl-10 pr-10"
              />
              <Lock className="absolute left-3 top-9 w-5 h-5 text-gray-400 pointer-events-none" />
              <button
                type="button"
                onClick={() => setShowPassword(!showPassword)}
                className="absolute right-3 top-9 text-gray-400 hover:text-white transition-colors"
              >
                {showPassword ? <EyeOff className="w-5 h-5" /> : <Eye className="w-5 h-5" />}
              </button>
            </div>

            <div className="relative">
              <GlassInput
                label="确认密码"
                type={showConfirmPassword ? 'text' : 'password'}
                name="confirmPassword"
                placeholder="再次输入密码"
                value={formData.confirmPassword}
                onChange={handleChange}
                error={errors.confirmPassword}
                className="pl-10 pr-10"
              />
              <Lock className="absolute left-3 top-9 w-5 h-5 text-gray-400 pointer-events-none" />
              <button
                type="button"
                onClick={() => setShowConfirmPassword(!showConfirmPassword)}
                className="absolute right-3 top-9 text-gray-400 hover:text-white transition-colors"
              >
                {showConfirmPassword ? <EyeOff className="w-5 h-5" /> : <Eye className="w-5 h-5" />}
              </button>
            </div>

            <div className="flex items-start gap-2 text-sm">
              <input
                type="checkbox"
                className="w-4 h-4 mt-0.5 rounded border-white/20 bg-white/10 text-primary focus:ring-primary"
                required
              />
              <span className="text-gray-400">
                我同意{' '}
                <a href="#" className="text-primary hover:text-primary-light transition-colors">
                  服务条款
                </a>
                {' '}和{' '}
                <a href="#" className="text-primary hover:text-primary-light transition-colors">
                  隐私政策
                </a>
              </span>
            </div>

            <GlassButton
              type="submit"
              variant="primary"
              loading={isLoading}
              className="w-full py-3 text-lg"
            >
              注册
            </GlassButton>
          </form>

          <div className="mt-6 text-center">
            <p className="text-gray-400">
              已有账户？{' '}
              <Link to="/login" className="text-primary hover:text-primary-light transition-colors font-medium">
                立即登录
              </Link>
            </p>
          </div>
        </GlassCard>
      </div>
    </div>
  );
}
