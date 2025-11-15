import type { User } from "@/domain/types"
import { useAuthStorage } from "@/hooks/use-auth-storage"
import apiClient from "@/services/api-client"
import { useNavigate } from "@tanstack/react-router"
import { useMutation } from "@tanstack/react-query"

type LoginCredentials = {
  usernameOrEmail: string
  password: string
}

type LoginResponse = {
  token: string
  user: User
}

const login = async (credentials: LoginCredentials): Promise<LoginResponse> => {
  const { data } = await apiClient.post('/auth/login', credentials)
  return data
}

export const useLogin = () => {
  const navigate = useNavigate()
  const { setToken } = useAuthStorage()

  return useMutation({
    mutationFn: login,
    onSuccess: (data) => {
      setToken(data.token, data.user)
      navigate({ to: '/' })
    },
    onError: (error) => {
      console.error('Login failed:', error)
      // TODO: Add user-facing error toast
    },
  })
}