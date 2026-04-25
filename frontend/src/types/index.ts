export interface User {
  id: string;
  email: string;
  username: string;
  avatar?: string;
  created_at: string;
}

export interface Team {
  id: string;
  name: string;
  description?: string;
  owner_id: string;
  owner_name?: string;
  member_count?: number;
  created_at: string;
}

export type MemberRole = 'owner' | 'admin' | 'member';

export interface TeamMember {
  id: string;
  team_id: string;
  user_id: string;
  username: string;
  avatar?: string;
  role: MemberRole;
  joined_at: string;
}

export type InviteStatus = 'pending' | 'accepted' | 'rejected' | 'expired';

export interface Invite {
  id: string;
  team_id: string;
  team_name: string;
  inviter_id: string;
  inviter_name: string;
  invitee_email: string;
  status: InviteStatus;
  created_at: string;
  expires_at: string;
}

export interface DailyLog {
  id: string;
  user_id: string;
  username: string;
  avatar?: string;
  team_id?: string;
  team_name?: string;
  content: string;
  date: string;
  is_shared: boolean;
  created_at: string;
  updated_at: string;
}

export interface Share {
  id: string;
  log_id: string;
  share_token: string;
  share_url: string;
  shared_by: string;
  shared_by_name: string;
  shared_to_team_id?: string;
  shared_to_team_name?: string;
  expires_at?: string;
  created_at: string;
}

export interface ApiResponse<T> {
  success: boolean;
  data?: T;
  message?: string;
  error?: string;
}

export interface LoginRequest {
  email: string;
  password: string;
}

export interface RegisterRequest {
  email: string;
  username: string;
  password: string;
}

export interface LoginResponse {
  token: string;
  user: User;
}

export interface CreateTeamRequest {
  name: string;
  description?: string;
}

export interface CreateDailyLogRequest {
  team_id?: string;
  content: string;
  date?: string;
}

export interface CreateInviteRequest {
  team_id: string;
  invitee_email: string;
}

export interface CreateShareRequest {
  log_id: string;
  share_to_team_id?: string;
  expires_at?: string;
}
