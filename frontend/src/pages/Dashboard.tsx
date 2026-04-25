import { useEffect, useState } from 'react';
import { Link, useNavigate } from 'react-router-dom';
import { Plus, Users, BookOpen, TrendingUp, Clock, Calendar, Share2 } from 'lucide-react';
import GlassCard from '@/components/ui/GlassCard';
import GlassButton from '@/components/ui/GlassButton';
import Modal from '@/components/ui/Modal';
import { GlassTextarea } from '@/components/ui/GlassInput';
import { useAuthStore } from '@/store/authStore';
import { dailyLogApi, teamApi } from '@/services/api';
import type { DailyLog, Team } from '@/types';

export default function Dashboard() {
  const navigate = useNavigate();
  const { isAuthenticated, user } = useAuthStore();
  const [teams, setTeams] = useState<Team[]>([]);
  const [todayLogs, setTodayLogs] = useState<DailyLog[]>([]);
  const [isCreateModalOpen, setIsCreateModalOpen] = useState(false);
  const [newLogContent, setNewLogContent] = useState('');
  const [selectedTeam, setSelectedTeam] = useState<string>('');
  const [isLoading, setIsLoading] = useState(true);
  const [isSubmitting, setIsSubmitting] = useState(false);

  useEffect(() => {
    if (!isAuthenticated) {
      navigate('/login');
      return;
    }
    loadData();
  }, [isAuthenticated, navigate]);

  const loadData = async () => {
    setIsLoading(true);
    try {
      const [teamsResponse, logsResponse] = await Promise.all([
        teamApi.getMyTeams(),
        dailyLogApi.getMyLogs(),
      ]);
      
      if (teamsResponse.success && teamsResponse.data) {
        setTeams(teamsResponse.data);
      }
      
      if (logsResponse.success && logsResponse.data) {
        setTodayLogs(logsResponse.data);
      }
    } catch (error) {
      console.error('Failed to load data:', error);
    } finally {
      setIsLoading(false);
    }
  };

  const handleCreateLog = async () => {
    if (!newLogContent.trim()) return;
    
    setIsSubmitting(true);
    try {
      const response = await dailyLogApi.createLog({
        content: newLogContent,
        team_id: selectedTeam || undefined,
      });
      
      if (response.success && response.data) {
        setTodayLogs((prev) => [response.data!, ...prev]);
        setNewLogContent('');
        setSelectedTeam('');
        setIsCreateModalOpen(false);
      }
    } catch (error) {
      console.error('Failed to create log:', error);
    } finally {
      setIsSubmitting(false);
    }
  };

  const stats = [
    {
      icon: Users,
      label: '我的团队',
      value: teams.length,
      color: 'from-primary to-primary-light',
      link: '/teams',
    },
    {
      icon: BookOpen,
      label: '今日记录',
      value: todayLogs.length,
      color: 'from-secondary to-purple-400',
      link: '/logs',
    },
    {
      icon: TrendingUp,
      label: '活跃天数',
      value: 7,
      color: 'from-accent to-cyan-400',
      link: '/logs',
    },
  ];

  if (!isAuthenticated) return null;

  return (
    <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-8">
      <div className="mb-8 animate-fade-in">
        <h1 className="text-3xl font-bold mb-2">
          你好，<span className="gradient-text">{user?.username}</span> 👋
        </h1>
        <p className="text-gray-400">今天准备好记录你的工作了吗？</p>
      </div>

      <div className="grid grid-cols-1 md:grid-cols-3 gap-6 mb-8">
        {stats.map((stat, index) => (
          <Link
            key={index}
            to={stat.link}
            className="block animate-slide-up"
            style={{ animationDelay: `${index * 100}ms` }}
          >
            <GlassCard className="cursor-pointer group">
              <div className="flex items-center gap-4">
                <div className={`w-12 h-12 rounded-xl bg-gradient-to-br ${stat.color} flex items-center justify-center group-hover:scale-110 transition-transform`}>
                  <stat.icon className="w-6 h-6 text-white" />
                </div>
                <div>
                  <p className="text-gray-400 text-sm">{stat.label}</p>
                  <p className="text-2xl font-bold">{stat.value}</p>
                </div>
              </div>
            </GlassCard>
          </Link>
        ))}
      </div>

      <div className="grid grid-cols-1 lg:grid-cols-3 gap-6">
        <div className="lg:col-span-2 space-y-6">
          <div className="flex items-center justify-between">
            <h2 className="text-xl font-semibold flex items-center gap-2">
              <Calendar className="w-5 h-5 text-primary" />
              今日记录
            </h2>
            <GlassButton
              variant="primary"
              onClick={() => setIsCreateModalOpen(true)}
            >
              <Plus className="w-4 h-4" />
              添加记录
            </GlassButton>
          </div>

          {isLoading ? (
            <div className="space-y-4">
              {[1, 2, 3].map((i) => (
                <GlassCard key={i} className="animate-pulse">
                  <div className="h-20" />
                </GlassCard>
              ))}
            </div>
          ) : todayLogs.length === 0 ? (
            <GlassCard className="text-center py-12">
              <BookOpen className="w-16 h-16 mx-auto text-gray-500 mb-4" />
              <h3 className="text-lg font-medium mb-2">还没有记录</h3>
              <p className="text-gray-400 mb-4">开始记录你今天的工作吧！</p>
              <GlassButton
                variant="primary"
                onClick={() => setIsCreateModalOpen(true)}
              >
                <Plus className="w-4 h-4" />
                创建第一条记录
              </GlassButton>
            </GlassCard>
          ) : (
            <div className="space-y-4">
              {todayLogs.map((log, index) => (
                <GlassCard
                  key={log.id}
                  className="animate-slide-up"
                  style={{ animationDelay: `${index * 50}ms` }}
                >
                  <div className="flex items-start justify-between mb-3">
                    <div className="flex items-center gap-3">
                      <div className="w-10 h-10 rounded-full bg-gradient-to-br from-primary to-secondary flex items-center justify-center">
                        <span className="text-white font-medium">
                          {log.username.charAt(0).toUpperCase()}
                        </span>
                      </div>
                      <div>
                        <p className="font-medium">{log.username}</p>
                        <div className="flex items-center gap-2 text-sm text-gray-400">
                          <Clock className="w-3 h-3" />
                          <span>
                            {new Date(log.created_at).toLocaleTimeString('zh-CN', {
                              hour: '2-digit',
                              minute: '2-digit',
                            })}
                          </span>
                          {log.team_name && (
                            <>
                              <span>•</span>
                              <span className="text-primary">{log.team_name}</span>
                            </>
                          )}
                        </div>
                      </div>
                    </div>
                    {log.is_shared && (
                      <span className="flex items-center gap-1 text-xs text-accent bg-accent/10 px-2 py-1 rounded-full">
                        <Share2 className="w-3 h-3" />
                        已分享
                      </span>
                    )}
                  </div>
                  <p className="text-gray-300 leading-relaxed">{log.content}</p>
                </GlassCard>
              ))}
            </div>
          )}
        </div>

        <div className="space-y-6">
          <div>
            <h2 className="text-xl font-semibold flex items-center gap-2 mb-4">
              <Users className="w-5 h-5 text-secondary" />
              我的团队
            </h2>
            
            {teams.length === 0 ? (
              <GlassCard className="text-center py-8">
                <Users className="w-12 h-12 mx-auto text-gray-500 mb-3" />
                <p className="text-gray-400 mb-3">还没有加入任何团队</p>
                <Link to="/teams">
                  <GlassButton variant="primary" size="sm">
                    <Plus className="w-4 h-4" />
                    创建或加入团队
                  </GlassButton>
                </Link>
              </GlassCard>
            ) : (
              <div className="space-y-3">
                {teams.map((team) => (
                  <Link key={team.id} to={`/teams/${team.id}`}>
                    <GlassCard className="cursor-pointer">
                      <div className="flex items-center gap-3">
                        <div className="w-10 h-10 rounded-lg bg-gradient-to-br from-secondary to-purple-400 flex items-center justify-center">
                          <span className="text-white font-bold">
                            {team.name.charAt(0).toUpperCase()}
                          </span>
                        </div>
                        <div className="flex-1 min-w-0">
                          <p className="font-medium truncate">{team.name}</p>
                          <p className="text-sm text-gray-400">
                            {team.member_count || 0} 名成员
                          </p>
                        </div>
                      </div>
                    </GlassCard>
                  </Link>
                ))}
              </div>
            )}
          </div>

          <Link to="/logs">
            <GlassCard className="cursor-pointer group">
              <div className="flex items-center justify-between">
                <div className="flex items-center gap-3">
                  <div className="w-10 h-10 rounded-lg bg-gradient-to-br from-accent to-cyan-400 flex items-center justify-center">
                    <BookOpen className="w-5 h-5 text-white" />
                  </div>
                  <div>
                    <p className="font-medium">查看全部记录</p>
                    <p className="text-sm text-gray-400">查看历史记录和统计</p>
                  </div>
                </div>
                <span className="text-gray-400 group-hover:text-white transition-colors">
                  →
                </span>
              </div>
            </GlassCard>
          </Link>
        </div>
      </div>

      <Modal
        isOpen={isCreateModalOpen}
        onClose={() => setIsCreateModalOpen(false)}
        title="添加今日记录"
        size="lg"
      >
        <form
          onSubmit={(e) => {
            e.preventDefault();
            handleCreateLog();
          }}
          className="space-y-4"
        >
          <GlassTextarea
            label="今天做了什么？"
            placeholder="记录你今天完成的工作、学习或其他事情..."
            value={newLogContent}
            onChange={(e) => setNewLogContent(e.target.value)}
            rows={6}
          />

          {teams.length > 0 && (
            <div className="space-y-1">
              <label className="block text-sm font-medium text-gray-300">
                关联团队（可选）
              </label>
              <select
                value={selectedTeam}
                onChange={(e) => setSelectedTeam(e.target.value)}
                className="glass-input w-full rounded-xl"
              >
                <option value="">不关联团队</option>
                {teams.map((team) => (
                  <option key={team.id} value={team.id}>
                    {team.name}
                  </option>
                ))}
              </select>
            </div>
          )}

          <div className="flex justify-end gap-3 pt-4">
            <GlassButton
              type="button"
              variant="ghost"
              onClick={() => setIsCreateModalOpen(false)}
            >
              取消
            </GlassButton>
            <GlassButton
              type="submit"
              variant="primary"
              loading={isSubmitting}
              disabled={!newLogContent.trim()}
            >
              保存记录
            </GlassButton>
          </div>
        </form>
      </Modal>
    </div>
  );
}
