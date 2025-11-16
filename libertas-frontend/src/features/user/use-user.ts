import { useQuery } from "@tanstack/react-query";
import { getMe } from "@/services/user-service";

const USER_KEY = ["user"];

/**
 * Query hook to fetch the current user's details.
 * @param enabled Whether the query should be enabled to run.
 */
export const useGetMe = (enabled: boolean) => {
  return useQuery({
    queryKey: [USER_KEY, "me"],
    queryFn: getMe,
    enabled: enabled, // Only run if enabled (e.g., if token exists)
    staleTime: 1000 * 60 * 5, // Cache user data for 5 minutes
  });
};