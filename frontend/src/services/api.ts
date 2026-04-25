import axios from 'axios';
import type {
  User,
  Team,
  TeamMember,
  Invite,
  DailyLog,
  Share,
  ApiResponse,
  LoginRequest,
  RegisterRequest,
  LoginResponse,
  CreateTeamRequest,
  CreateDailyLogRequest,
  CreateInviteRequest,
  CreateShareRequest,
} from '@/types';

const api = axios.create({
  baseURL: '/api',
  headers: {
    'Content-Type': 'application/json',
  },
});

api.interceptors.request.use((config) => {
  const token = localStorage.getItem('token');
  if (token) {
    config.headers.Authorization = `Bearer ${token}`;
  }
  return config;
});

api.interceptors.response.use(
  (response) => response,
  (error) => {
    if (error.response?.status === 401) {
      localStorage.removeItem('token');
      localStorage.removeItem('user');
      window.location.href = '/login';
    }
    return Promise.reject(error);
  }
);

export const authApi = {
  login: async (data: LoginRequest): Promise<ApiResponse<LoginResponse>> => {
    const response = await api.post('/auth/login', data);
    return response.data;
  },

  register: async (data: RegisterRequest): Promise<ApiResponse<LoginResponse>> => {
    const response = await api.post('/auth/register', data);
    return response.data;
  },

  getMe: async (): Promise<ApiResponse<User>> => {
    const response = await api.get('/auth/me');
    return response.data;
  },
};

export const userApi = {
  search: async (query: string): Promise<ApiResponse<User[]>> => {
    const response = await api.get(`/users/search?q=${encodeURIComponent(query)}`);
    return response.data;
  },
};

export const teamApi = {
  getMyTeams: async (): Promise<ApiResponse<Team[]>> => {
    const response = await api.get('/teams');
    return response.data;
  },

  getTeam: async (id: string): Promise<ApiResponse<Team>> => {
    const response = await api.get(`/teams/${id}`);
    return response.data;
  },

  createTeam: async (data: CreateTeamRequest): Promise<ApiResponse<Team>> => {
    const response = await api.post('/teams', data);
    return response.data;
  },

  updateTeam: async (id: string, data: Partial<CreateTeamRequest>): Promise<ApiResponse<Team>> => {
    const response = await api.put(`/teams/${id}`, data);
    return response.data;
  },

  deleteTeam: async (id: string): Promise<void> => {
    await api.delete(`/teams/${id}`);
  },

  getMembers: async (teamId: string): Promise<ApiResponse<TeamMember[]>> => {
    const response = await api.get(`/teams/${teamId}/members`);
    return response.data;
  },

  removeMember: async (teamId: string, userId: string): Promise<void> => {
    await api.delete(`/teams/${teamId}/members/${userId}`);
  },
};

export const inviteApi = {
  createInvite: async (data: CreateInviteRequest): Promise<ApiResponse<Invite>> => {
    const response = await api.post('/invites', data);
    return response.data;
  },

  getMyInvites: async (): Promise<ApiResponse<Invite[]>> => {
    const response = await api.get('/invites/me');
    return response.data;
  },

  getSentInvites: async (teamId: string): Promise<ApiResponse<Invite[]>> => {
    const response = await api.get(`/invites/team/${teamId}`);
    return response.data;
  },

  respondInvite: async (inviteId: string, accept: boolean): Promise<void> => {
    await api.put(`/invites/${inviteId}/respond`, { accept });
  },

  cancelInvite: async (inviteId: string): Promise<void> => {
    await api.delete(`/invites/${inviteId}`);
  },
};

export const dailyLogApi = {
  getMyLogs: async (date?: string): Promise<ApiResponse<DailyLog[]>> => {
    const url = date ? `/logs/me?date=${date}` : '/logs/me';
    const response = await api.get(url);
    return response.data;
  },

  getTeamLogs: async (teamId: string, date?: string): Promise<ApiResponse<DailyLog[]>> => {
    const url = date ? `/logs/team/${teamId}?date=${date}` : `/logs/team/${teamId}`;
    const response = await api.get(url);
    return response.data;
  },

  getLog: async (id: string): Promise<ApiResponse<DailyLog>> => {
    const response = await api.get(`/logs/${id}`);
    return response.data;
  },

  createLog: async (data: CreateDailyLogRequest): Promise<ApiResponse<DailyLog>> => {
    const response = await api.post('/logs', data);
    return response.data;
  },

  updateLog: async (id: string, data: Partial<CreateDailyLogRequest>): Promise<ApiResponse<DailyLog>> => {
    const response = await api.put(`/logs/${id}`, data);
    return response.data;
  },

  deleteLog: async (id: string): Promise<void> => {
    await api.delete(`/logs/${id}`);
  },
};

export const shareApi = {
  createShare: async (data: CreateShareRequest): Promise<ApiResponse<Share>> => {
    const response = await api.post('/shares', data);
    return response.data;
  },

  getShare: async (token: string): Promise<ApiResponse<Share>> => {
    const response = await api.get(`/shares/${token}`);
    return response.data;
  },

  getMyShares: async (): Promise<ApiResponse<Share[]>> => {
    const response = await api.get('/shares/me');
    return response.data;
  },

  revokeShare: async (shareId: string): Promise<void> => {
    await api.delete(`/shares/${shareId}`);
  },
};

export default api;
