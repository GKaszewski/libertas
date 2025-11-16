import type { User } from "@/domain/types";
import apiClient from "@/services/api-client";

/**
 * Fetches the currently authenticated user's details.
 */
export const getMe = async (): Promise<User> => {
  const { data } = await apiClient.get("/users/me");
  return data;
};