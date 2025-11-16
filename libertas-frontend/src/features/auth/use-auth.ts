import { useAuthStorage } from "@/hooks/use-auth-storage";
import { useNavigate } from "@tanstack/react-router";
import { useMutation } from "@tanstack/react-query";
import { login, register } from "@/services/auth-service";

// Types
export type LoginCredentials = {
  usernameOrEmail: string;
  password: string;
};

export type LoginResponse = {
  token: string;
};

export type RegisterPayload = LoginCredentials & {
  email: string;
};

/**
 * Mutation hook for user login.
 */
export const useLogin = () => {
  const navigate = useNavigate();
  const { setToken } = useAuthStorage();

  return useMutation({
    mutationFn: login,
    onSuccess: (data) => {
      setToken(data.token);
      navigate({ to: "/" });
    },
    onError: (error) => {
      console.error("Login failed:", error);
      // TODO: Add user-facing error toast
    },
  });
};

/**
 * Mutation hook for user registration.
 */
export const useRegister = () => {
  const navigate = useNavigate();

  return useMutation({
    mutationFn: register,
    onSuccess: () => {
      // After successful registration, send them to the login page
      // TODO: Add a success toast: "Registration successful! Please log in."
      navigate({ to: "/login" });
    },
    onError: (error) => {
      console.error("Registration failed:", error);
      // TODO: Add user-facing error toast
    },
  });
};