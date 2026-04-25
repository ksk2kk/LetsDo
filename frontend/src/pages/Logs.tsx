import { useEffect, useState } from 'react';
import { useNavigate } from 'react-router-dom';
import { Plus, Calendar, Share2, Edit2, Trash2, ChevronLeft, ChevronRight, Clock, Users } from 'lucide-react';
import GlassCard from '@/components/ui/GlassCard';
import GlassButton from '@/components/ui/GlassButton';
import Modal from '@/components/ui/Modal';
import { GlassTextarea } from '@/components/ui/GlassInput';
import { useAuthStore } from '@/store/authStore';
import { dailyLogApi, shareApi, teamApi } from '@/services/api';
import type { DailyLog, Team, CreateShareRequest } from '@/types';

export default function Logs() {
  const navigate = useNavigate();
  const { isAuthenticated } = useAuthStore();
  const [logs, setLogs] = useState<DailyLog[]>([]);
  const [teams, setTeams] = useState<Team[]>([]);
  const [selectedDate, setSelectedDate] = useState(new Date());
  const [isLoading, setIsLoading] = useState(true);
  const [isCreateModalOpen, setIsCreateModalOpen] = useState(false);
  const [isShareModalOpen, setIsShareModalOpen] = useState(false);
  const [selectedLog, setSelectedLog] = useState<DailyLog | null>(null);
  const [newLogContent, setNewLogContent] = useState('');
  const [selectedTeam, setSelectedTeam] = useState<string>('');
  const [shareWithTeam, setShareWithTeam] = useState<string>('');
  const [generatedShareLink, setGeneratedShareLink] = useState<string>('');
  const [isSubmitting, setIsSubmitting] = useState(false);

  useEffect(() => {
    if (!isAuthenticated) {
      navigate('/login');
      return;
    }
    loadData();
  }, [isAuthenticated, navigate, selectedDate]);

  const loadData = async () => {
    setIsLoading(true);
    try {
      const dateStr = selectedDate.toISOString().split('T')[0];
      const [logsResponse, teamsResponse] = await Promise.all([
        dailyLogApi.getMyLogs(dateStr),
        teamApi.getMyTeams(),
      ]);
      
      if (logsResponse.success && logsResponse.data) {
        setLogs(logsResponse.data);
      }
      
      if (teamsResponse.success && teamsResponse.data) {
        setTeams(teamsResponse.data);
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
      const dateStr = selectedDate.toISOString().split('T')[0];
      const response = await dailyLogApi.createLog({
        content: newLogContent,
        team_id: selectedTeam || undefined,
        date: dateStr,
      });
      
      if (response.success && response.data) {
        setLogs((prev) => [response.data!, ...prev]);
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

  const handleShareLog = async () => {
    if (!selectedLog) return;
    
    setIsSubmitting(true);
    try {
      const request: CreateShareRequest = {
        log_id: selectedLog.id,
      };
      
      if (shareWithTeam) {
        request.share_to_team_id = shareWithTeam;
      }
      
      const response = await shareApi.createShare(request);
      
      if (response.success && response.data) {
        setGeneratedShareLink(`${window.location.origin}/share/${response.data.share_token}`);
      }
    } catch (error) {
      console.error('Failed to share log:', error);
    } finally {
      setIsSubmitting(false);
    }
  };

  const handleDeleteLog = async (logId: string) => {
    try {
      await dailyLogApi.deleteLog(logId);
      setLogs((prev) => prev.filter((l) => l.id !== logId));
    } catch (error) {
      console.error('Failed to delete log:', error);
    }
  };

  const changeDate = (days: number) => {
    setSelectedDate((prev) => {
      const newDate = new Date(prev);
      newDate.setDate(newDate.getDate() + days);
      return newDate;
    });
  };

  const isToday = selectedDate.toDateString() === new Date().toDateString();

  if (!isAuthenticated) return null;

  return (
    <div className="max-w-4xl mx-auto px-4 sm:px-6 lg:px-8 py-8">
      <div className="animate-fade-in">
        <div className="flex flex-col sm:flex-row items-start sm:items-center justify-between mb-8 gap-4">
          <div>
            <h1 className="text-3xl font-bold mb-2 flex items-center gap-3">
              <BookOpen className="w-8 h-8 text-accent" />
              我的记录
            </h1>
            <p className="text-gray-400">记录和分享您的工作</p>
          </div>
          <GlassButton
            variant="primary"
            onClick={() => setIsCreateModalOpen(true)}
          >
            <Plus className="w-4 h-4" />
            新建记录
          </GlassButton>
        </div>

        <GlassCard className="mb-6">
          <div className="flex items-center justify-between">
            <GlassButton
              variant="ghost"
              onClick={() => changeDate(-1)}
              className="p-2"
            >
              <ChevronLeft className="w-5 h-5" />
            </GlassButton>

            <div className="text-center">
              <p className="text-2xl font-semibold">
                {selectedDate.toLocaleDateString('zh-CN', {
                  year: 'numeric',
                  month: 'long',
                  day: 'numeric',
                })}
              </p>
              <p className="text-sm text-gray-400">
                {selectedDate.toLocaleDateString('zh-CN', { weekday: 'long' })}
                {isToday && <span className="ml-2 text-primary">(今天)</span>}
              </p>
            </div>

            <GlassButton
              variant="ghost"
              onClick={() => changeDate(1)}
              className="p-2"
            >
              <ChevronRight className="w-5 h-5" />
            </GlassButton>
          </div>
        </GlassCard>

        {isLoading ? (
          <div className="space-y-4">
            {[1, 2, 3].map((i) => (
              <GlassCard key={i} className="animate-pulse">
                <div className="h-24" />
              </GlassCard>
            ))}
          </div>
        ) : logs.length === 0 ? (
          <GlassCard className="text-center py-16">
            <BookOpen className="w-20 h-20 mx-auto text-gray-500 mb-4" />
            <h2 className="text-xl font-semibold mb-2">还没有记录</h2>
            <p className="text-gray-400 mb-6">
              记录一下您今天做了什么吧
            </p>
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
            {logs.map((log, index) => (
              <GlassCard
                key={log.id}
                className="animate-slide-up"
                style={{ animationDelay: `${index * 50}ms` }}
              >
                <div className="flex items-start justify-between mb-3">
                  <div className="flex items-center gap-3">
                    <div className="w-10 h-10 rounded-full bg-gradient-to-br from-accent to-cyan-400 flex items-center justify-center">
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
                            <span className="flex items-center gap-1 text-primary">
                              <Users className="w-3 h-3" />
                              {log.team_name}
                            </span>
                          </>
                        )}
                      </div>
                    </div>
                  </div>
                  <div className="flex items-center gap-1">
                    {log.is_shared && (
                      <span className="flex items-center gap-1 text-xs text-accent bg-accent/10 px-2 py-1 rounded-full">
                        <Share2 className="w-3 h-3" />
                        已分享
                      </span>
                    )}
                    <GlassButton
                      variant="ghost"
                      onClick={() => {
                        setSelectedLog(log);
                        setShareWithTeam('');
                        setGeneratedShareLink('');
                        setIsShareModalOpen(true);
                      }}
                      className="p-2"
                      title="分享"
                    >
                      <Share2 className="w-4 h-4" />
                    </GlassButton>
                    <GlassButton
                      variant="ghost"
                      onClick={() => handleDeleteLog(log.id)}
                      className="p-2 text-red-400 hover:text-red-300"
                      title="删除"
                    >
                      <Trash2 className="w-4 h-4" />
                    </GlassButton>
                  </div>
                </div>
                <p className="text-gray-300 leading-relaxed whitespace-pre-wrap">
                  {log.content}
                </p>
              </GlassCard>
            ))}
          </div>
        )}
      </div>

      <Modal
        isOpen={isCreateModalOpen}
        onClose={() => setIsCreateModalOpen(false)}
        title="新建记录"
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
            placeholder="记录您今天完成的工作、学习或其他事情..."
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

      <Modal
        isOpen={isShareModalOpen}
        onClose={() => {
          setIsShareModalOpen(false);
          setSelectedLog(null);
          setGeneratedShareLink('');
          setShareWithTeam('');
        }}
        title="分享记录"
      >
        {generatedShareLink ? (
          <div className="space-y-4">
            <div className="text-center py-4">
              <Share2 className="w-16 h-16 mx-auto text-accent mb-4" />
              <h3 className="text-lg font-semibold mb-2">分享链接已生成！</h3>
              <p className="text-gray-400 text-sm">复制以下链接分享给您的团队成员</p>
            </div>
            <GlassCard>
              <p className="text-sm text-gray-400 mb-2">分享链接</p>
              <p className="font-mono text-sm break-all bg-black/20 p-3 rounded-lg">
                {generatedShareLink}
              </p>
            </GlassCard>
            <GlassButton
              variant="primary"
              onClick={() => {
                navigator.clipboard.writeText(generatedShareLink);
              }}
              className="w-full"
            >
              复制链接
            </GlassButton>
          </div>
        ) : (
          <div className="space-y-4">
            {selectedLog && (
              <GlassCard className="bg-white/5">
                <p className="text-sm text-gray-400 mb-2">要分享的内容</p>
                <p className="text-gray-300">{selectedLog.content}</p>
              </GlassCard>
            )}

            {teams.length > 0 && (
              <div className="space-y-1">
                <label className="block text-sm font-medium text-gray-300">
                  分享到团队（可选）
                </label>
                <select
                  value={shareWithTeam}
                  onChange={(e) => setShareWithTeam(e.target.value)}
                  className="glass-input w-full rounded-xl"
                >
                  <option value="">创建公开链接</option>
                  {teams.map((team) => (
                    <option key={team.id} value={team.id}>
                      {team.name}
                    </option>
                  ))}
                </select>
                <p className="text-xs text-gray-500">
                  选择团队后，只有该团队成员才能访问此分享链接
                </p>
              </div>
            )}

            <div className="flex justify-end gap-3 pt-4">
              <GlassButton
                type="button"
                variant="ghost"
                onClick={() => {
                  setIsShareModalOpen(false);
                  setSelectedLog(null);
                }}
              >
                取消
              </GlassButton>
              <GlassButton
                variant="primary"
                onClick={handleShareLog}
                loading={isSubmitting}
              >
                生成分享链接
              </GlassButton>
            </div>
          </div>
        )}
      </Modal>
    </div>
  );
}

function BookOpen({ className }: { className?: string }) {
  return (
    <svg
      xmlns="http://www.w3.org/2000/svg"
      width="24"
      height="24"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="2"
      strokeLinecap="round"
      strokeLinejoin="round"
      className={className}
    >
      <path d="M2 3h6a4 4 0 0 1 4 4v14a3 3 0 0 0-3-3H2z" />
      <path d="M22 3h-6a4 4 0 0 0-4 4v14a3 3 0 0 1 3-3h7z" />
    </svg>
  );
}
