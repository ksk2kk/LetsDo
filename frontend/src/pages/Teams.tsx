import { useEffect, useState } from 'react';
import { useNavigate } from 'react-router-dom';
import { Plus, Users, Settings, UserPlus, MoreHorizontal, ChevronRight, X, Send, BellRing } from 'lucide-react';
import GlassCard from '@/components/ui/GlassCard';
import GlassButton from '@/components/ui/GlassButton';
import Modal from '@/components/ui/Modal';
import { GlassInput } from '@/components/ui/GlassInput';
import { useAuthStore } from '@/store/authStore';
import { teamApi, inviteApi } from '@/services/api';
import type { Team, Invite, CreateTeamRequest } from '@/types';

export default function Teams() {
  const navigate = useNavigate();
  const { isAuthenticated, user } = useAuthStore();
  const [teams, setTeams] = useState<Team[]>([]);
  const [myInvites, setMyInvites] = useState<Invite[]>([]);
  const [isLoading, setIsLoading] = useState(true);
  const [isCreateModalOpen, setIsCreateModalOpen] = useState(false);
  const [isInviteModalOpen, setIsInviteModalOpen] = useState(false);
  const [selectedTeam, setSelectedTeam] = useState<Team | null>(null);
  const [newTeam, setNewTeam] = useState<CreateTeamRequest>({ name: '', description: '' });
  const [inviteEmail, setInviteEmail] = useState('');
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
      const [teamsResponse, invitesResponse] = await Promise.all([
        teamApi.getMyTeams(),
        inviteApi.getMyInvites(),
      ]);
      
      if (teamsResponse.success && teamsResponse.data) {
        setTeams(teamsResponse.data);
      }
      
      if (invitesResponse.success && invitesResponse.data) {
        setMyInvites(invitesResponse.data);
      }
    } catch (error) {
      console.error('Failed to load data:', error);
    } finally {
      setIsLoading(false);
    }
  };

  const handleCreateTeam = async () => {
    if (!newTeam.name.trim()) return;
    
    setIsSubmitting(true);
    try {
      const response = await teamApi.createTeam(newTeam);
      if (response.success && response.data) {
        setTeams((prev) => [...prev, response.data!]);
        setNewTeam({ name: '', description: '' });
        setIsCreateModalOpen(false);
      }
    } catch (error) {
      console.error('Failed to create team:', error);
    } finally {
      setIsSubmitting(false);
    }
  };

  const handleSendInvite = async () => {
    if (!inviteEmail.trim() || !selectedTeam) return;
    
    setIsSubmitting(true);
    try {
      const response = await inviteApi.createInvite({
        team_id: selectedTeam.id,
        invitee_email: inviteEmail,
      });
      
      if (response.success) {
        setInviteEmail('');
        setIsInviteModalOpen(false);
        setSelectedTeam(null);
      }
    } catch (error) {
      console.error('Failed to send invite:', error);
    } finally {
      setIsSubmitting(false);
    }
  };

  const handleRespondInvite = async (inviteId: string, accept: boolean) => {
    try {
      await inviteApi.respondInvite(inviteId, accept);
      setMyInvites((prev) => prev.filter((i) => i.id !== inviteId));
      if (accept) {
        loadData();
      }
    } catch (error) {
      console.error('Failed to respond to invite:', error);
    }
  };

  if (!isAuthenticated) return null;

  return (
    <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-8">
      <div className="flex items-center justify-between mb-8 animate-fade-in">
        <div>
          <h1 className="text-3xl font-bold mb-2 flex items-center gap-3">
            <Users className="w-8 h-8 text-primary" />
            我的团队
          </h1>
          <p className="text-gray-400">管理您的团队和协作</p>
        </div>
        <GlassButton
          variant="primary"
          onClick={() => setIsCreateModalOpen(true)}
        >
          <Plus className="w-4 h-4" />
          创建团队
        </GlassButton>
      </div>

      {myInvites.length > 0 && (
        <div className="mb-8 animate-slide-up">
          <h2 className="text-lg font-semibold mb-4 flex items-center gap-2">
            <BellRing className="w-5 h-5 text-warning" />
            待处理的邀请 ({myInvites.length})
          </h2>
          <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4">
            {myInvites.map((invite) => (
              <GlassCard key={invite.id} className="border-l-4 border-l-warning">
                <div className="flex items-start justify-between mb-3">
                  <div>
                    <h3 className="font-semibold">{invite.team_name}</h3>
                    <p className="text-sm text-gray-400">
                      由 {invite.inviter_name} 邀请
                    </p>
                  </div>
                  <span className="text-xs bg-warning/20 text-warning px-2 py-1 rounded-full">
                    待处理
                  </span>
                </div>
                <div className="flex gap-2">
                  <GlassButton
                    variant="primary"
                    onClick={() => handleRespondInvite(invite.id, true)}
                    className="flex-1 !py-2 text-sm"
                  >
                    接受
                  </GlassButton>
                  <GlassButton
                    variant="danger"
                    onClick={() => handleRespondInvite(invite.id, false)}
                    className="flex-1 !py-2 text-sm"
                  >
                    拒绝
                  </GlassButton>
                </div>
              </GlassCard>
            ))}
          </div>
        </div>
      )}

      {isLoading ? (
        <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6">
          {[1, 2, 3].map((i) => (
            <GlassCard key={i} className="animate-pulse">
              <div className="h-32" />
            </GlassCard>
          ))}
        </div>
      ) : teams.length === 0 ? (
        <GlassCard className="text-center py-16">
          <Users className="w-20 h-20 mx-auto text-gray-500 mb-4" />
          <h2 className="text-xl font-semibold mb-2">还没有团队</h2>
          <p className="text-gray-400 mb-6">
            创建一个团队来与您的同事或朋友协作
          </p>
          <GlassButton
            variant="primary"
            onClick={() => setIsCreateModalOpen(true)}
          >
            <Plus className="w-4 h-4" />
            创建第一个团队
          </GlassButton>
        </GlassCard>
      ) : (
        <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6">
          {teams.map((team, index) => (
            <GlassCard
              key={team.id}
              className="cursor-pointer group animate-slide-up"
              style={{ animationDelay: `${index * 50}ms` }}
            >
              <div className="flex items-start justify-between mb-4">
                <div
                  className="w-12 h-12 rounded-xl bg-gradient-to-br from-secondary to-purple-400 flex items-center justify-center group-hover:scale-110 transition-transform"
                  onClick={() => navigate(`/teams/${team.id}`)}
                >
                  <span className="text-white text-xl font-bold">
                    {team.name.charAt(0).toUpperCase()}
                  </span>
                </div>
                <div className="flex items-center gap-1">
                  <GlassButton
                    variant="ghost"
                    onClick={(e) => {
                      e.stopPropagation();
                      setSelectedTeam(team);
                      setIsInviteModalOpen(true);
                    }}
                    className="p-2"
                    title="邀请成员"
                  >
                    <UserPlus className="w-4 h-4" />
                  </GlassButton>
                  <GlassButton
                    variant="ghost"
                    onClick={(e) => {
                      e.stopPropagation();
                    }}
                    className="p-2"
                    title="设置"
                  >
                    <Settings className="w-4 h-4" />
                  </GlassButton>
                </div>
              </div>

              <div
                onClick={() => navigate(`/teams/${team.id}`)}
              >
                <h3 className="text-lg font-semibold mb-1 group-hover:text-primary transition-colors">
                  {team.name}
                </h3>
                {team.description && (
                  <p className="text-sm text-gray-400 mb-3 line-clamp-2">
                    {team.description}
                  </p>
                )}
                <div className="flex items-center justify-between">
                  <div className="flex items-center gap-1 text-sm text-gray-400">
                    <Users className="w-4 h-4" />
                    <span>{team.member_count || 0} 名成员</span>
                  </div>
                  <ChevronRight className="w-5 h-5 text-gray-400 group-hover:text-primary group-hover:translate-x-1 transition-all" />
                </div>
              </div>
            </GlassCard>
          ))}
        </div>
      )}

      <Modal
        isOpen={isCreateModalOpen}
        onClose={() => setIsCreateModalOpen(false)}
        title="创建新团队"
      >
        <form
          onSubmit={(e) => {
            e.preventDefault();
            handleCreateTeam();
          }}
          className="space-y-4"
        >
          <GlassInput
            label="团队名称"
            placeholder="输入团队名称"
            value={newTeam.name}
            onChange={(e) => setNewTeam({ ...newTeam, name: e.target.value })}
          />
          <GlassInput
            label="团队描述（可选）"
            placeholder="描述您的团队"
            value={newTeam.description || ''}
            onChange={(e) => setNewTeam({ ...newTeam, description: e.target.value })}
          />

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
              disabled={!newTeam.name.trim()}
            >
              创建团队
            </GlassButton>
          </div>
        </form>
      </Modal>

      <Modal
        isOpen={isInviteModalOpen}
        onClose={() => {
          setIsInviteModalOpen(false);
          setSelectedTeam(null);
          setInviteEmail('');
        }}
        title={`邀请成员加入 ${selectedTeam?.name}`}
      >
        <form
          onSubmit={(e) => {
            e.preventDefault();
            handleSendInvite();
          }}
          className="space-y-4"
        >
          <div className="relative">
            <GlassInput
              label="成员邮箱"
              type="email"
              placeholder="输入要邀请的邮箱地址"
              value={inviteEmail}
              onChange={(e) => setInviteEmail(e.target.value)}
              className="pl-10"
            />
            <Send className="absolute left-3 top-9 w-5 h-5 text-gray-400 pointer-events-none" />
          </div>

          <p className="text-sm text-gray-400">
            邀请将发送到该邮箱，用户接受后即可加入团队。
          </p>

          <div className="flex justify-end gap-3 pt-4">
            <GlassButton
              type="button"
              variant="ghost"
              onClick={() => {
                setIsInviteModalOpen(false);
                setSelectedTeam(null);
                setInviteEmail('');
              }}
            >
              取消
            </GlassButton>
            <GlassButton
              type="submit"
              variant="primary"
              loading={isSubmitting}
              disabled={!inviteEmail.trim()}
            >
              发送邀请
            </GlassButton>
          </div>
        </form>
      </Modal>
    </div>
  );
}
