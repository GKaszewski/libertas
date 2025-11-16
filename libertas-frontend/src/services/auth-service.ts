import type { User } from "@/domain/types";
import apiClient from "@/services/api-client";
import type {
  LoginCredentials,
  LoginResponse,
  RegisterPayload,
} from "@/features/auth/use-auth";

/**
 * Logs in a user. The backend only returns a token.
 */
export const login = async (
  credentials: LoginCredentials,
): Promise<LoginResponse> => {
  const { data } = await apiClient.post("/auth/login", credentials);
  return data;
};

/**
 * Registers a new user. The backend returns the new User object (without a token).
 */
export const register = async (payload: RegisterPayload): Promise<User> => {
  const { data } = await apiClient.post("/auth/register", payload);
  return data;
};